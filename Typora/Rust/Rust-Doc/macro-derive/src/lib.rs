//! 过程宏演示：三种过程宏各一个。
//!
//! - 派生宏  `#[derive(Describe)]`  + 辅助属性 `#[describe(skip)]` / `#[describe(rename = "...")]`
//! - 属性宏  `#[timed]`             给函数套上计时
//! - 函数式  `sql!(select a, b from t where x = 1)`  编译期检查并生成 SQL 字符串
//!
//! 过程宏 crate 只能导出宏（`proc-macro = true`），所以使用方在另一个 crate：macro-demo。
//! 运行：`cargo run -p macro-demo`

use proc_macro::TokenStream;
use quote::{ToTokens, quote};
use syn::ext::IdentExt;
use syn::parse::{Parse, ParseStream};
use syn::punctuated::Punctuated;
use syn::{Data, DeriveInput, Fields, Ident, ItemFn, Lit, LitStr, Meta, Token, parse_macro_input};

// ───────────────────────── 1. 派生宏 ─────────────────────────

/// 为结构体生成 `describe()`（类型名 + 字段清单）和 `FIELD_NAMES` 常量。
///
/// 辅助属性：`#[describe(skip)]` 跳过字段；`#[describe(rename = "别名")]` 改显示名。
#[proc_macro_derive(Describe, attributes(describe))]
pub fn derive_describe(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    match expand_describe(&input) {
        Ok(ts) => ts.into(),
        // 错误变成 compile_error!，编译器会把红线画在 syn::Error 带的 span 上
        Err(e) => e.to_compile_error().into(),
    }
}

fn expand_describe(input: &DeriveInput) -> syn::Result<proc_macro2::TokenStream> {
    let name = &input.ident;
    let fields = match &input.data {
        Data::Struct(s) => match &s.fields {
            Fields::Named(f) => &f.named,
            _ => {
                return Err(syn::Error::new_spanned(
                    &input.ident,
                    "Describe 目前只支持具名字段的结构体",
                ));
            }
        },
        Data::Enum(e) => {
            return Err(syn::Error::new(e.enum_token.span, "Describe 不支持 enum"));
        }
        Data::Union(u) => {
            return Err(syn::Error::new(u.union_token.span, "Describe 不支持 union"));
        }
    };

    let mut lines: Vec<String> = Vec::new();
    let mut names: Vec<String> = Vec::new();
    for f in fields {
        let ident = f.ident.as_ref().unwrap();
        let ty = f.ty.to_token_stream().to_string().replace(' ', "");
        let mut skip = false;
        let mut shown = ident.to_string();
        for attr in f.attrs.iter().filter(|a| a.path().is_ident("describe")) {
            // 解析 #[describe(skip, rename = "x")]
            let metas = attr.parse_args_with(Punctuated::<Meta, Token![,]>::parse_terminated)?;
            for m in metas {
                match m {
                    Meta::Path(p) if p.is_ident("skip") => skip = true,
                    Meta::NameValue(nv) if nv.path.is_ident("rename") => {
                        if let syn::Expr::Lit(syn::ExprLit {
                            lit: Lit::Str(s), ..
                        }) = &nv.value
                        {
                            shown = s.value();
                        } else {
                            return Err(syn::Error::new_spanned(
                                &nv.value,
                                "rename 需要字符串字面量",
                            ));
                        }
                    }
                    other => {
                        return Err(syn::Error::new_spanned(other, "未知的 describe 选项"));
                    }
                }
            }
        }
        if skip {
            continue;
        }
        lines.push(format!("{shown}: {ty}"));
        names.push(shown);
    }
    let header = format!("{} {{ {} }}", name, lines.join(", "));
    let count = names.len();

    // 泛型要原样带上：impl<T: Bound> Foo<T>
    let (impl_g, ty_g, where_c) = input.generics.split_for_impl();
    Ok(quote! {
        impl #impl_g #name #ty_g #where_c {
            /// 由 #[derive(Describe)] 生成
            pub fn describe() -> &'static str { #header }
            /// 参与描述的字段名
            pub const FIELD_NAMES: [&'static str; #count] = [ #( #names ),* ];
        }
    })
}

// ───────────────────────── 2. 属性宏 ─────────────────────────

/// `#[timed]` 或 `#[timed("自定义标签")]`：打印函数耗时，返回值原样透传。
#[proc_macro_attribute]
pub fn timed(attr: TokenStream, item: TokenStream) -> TokenStream {
    let label: Option<LitStr> = if attr.is_empty() {
        None
    } else {
        Some(parse_macro_input!(attr as LitStr))
    };
    let func = parse_macro_input!(item as ItemFn);
    if func.sig.asyncness.is_some() {
        return syn::Error::new_spanned(func.sig.asyncness, "#[timed] 暂不支持 async fn")
            .to_compile_error()
            .into();
    }
    let ItemFn {
        attrs,
        vis,
        sig,
        block,
        ..
    } = func;
    let label = label
        .map(|l| l.value())
        .unwrap_or_else(|| sig.ident.to_string());
    quote! {
        #(#attrs)*
        #vis #sig {
            let __start = ::std::time::Instant::now();
            // 用闭包包住原函数体，这样 `return` 也能被计时
            let __result = (|| #block)();
            ::std::println!("[timed] {} 用时 {:?}", #label, __start.elapsed());
            __result
        }
    }
    .into()
}

// ───────────────────────── 3. 函数式宏 ─────────────────────────

/// `sql!(select a, b from users where age = 18)` → `"SELECT a, b FROM users WHERE age = 18"`
/// 写错关键字会在编译期报错。
#[proc_macro]
pub fn sql(input: TokenStream) -> TokenStream {
    let q = parse_macro_input!(input as SqlQuery);
    let text = q.render();
    quote!(#text).into()
}

struct SqlQuery {
    cols: Vec<Ident>,
    table: Ident,
    filter: Option<(Ident, Lit)>,
}

fn keyword(input: ParseStream, kw: &str) -> syn::Result<()> {
    // `where` 是 Rust 保留字，普通 Ident::parse 会拒绝，要用 IdentExt::parse_any
    let id = Ident::parse_any(input)?;
    if id.to_string().eq_ignore_ascii_case(kw) {
        Ok(())
    } else {
        Err(syn::Error::new(
            id.span(),
            format!("这里应该是关键字 `{kw}`"),
        ))
    }
}

impl Parse for SqlQuery {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        keyword(input, "select")?;
        let cols = Punctuated::<Ident, Token![,]>::parse_separated_nonempty(input)?
            .into_iter()
            .collect::<Vec<_>>();
        keyword(input, "from")?;
        let table: Ident = input.parse()?;
        let filter = if input.is_empty() {
            None
        } else {
            keyword(input, "where")?;
            let col: Ident = input.parse()?;
            input.parse::<Token![=]>()?;
            let lit: Lit = input.parse()?;
            Some((col, lit))
        };
        if !input.is_empty() {
            return Err(input.error("多余的内容"));
        }
        Ok(SqlQuery {
            cols,
            table,
            filter,
        })
    }
}

impl SqlQuery {
    fn render(&self) -> String {
        let cols: Vec<String> = self.cols.iter().map(|c| c.to_string()).collect();
        let mut s = format!("SELECT {} FROM {}", cols.join(", "), self.table);
        if let Some((c, l)) = &self.filter {
            let v = match l {
                Lit::Str(x) => format!("'{}'", x.value()),
                other => other.to_token_stream().to_string(),
            };
            s.push_str(&format!(" WHERE {c} = {v}"));
        }
        s
    }
}
