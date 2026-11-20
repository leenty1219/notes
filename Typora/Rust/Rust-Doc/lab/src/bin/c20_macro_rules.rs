//! # c20_macro_rules：声明宏 `macro_rules!` 全面演示
//!
//! 运行：`cargo run -p lab --bin c20_macro_rules`
//!
//! 观察（每个小节都是一种技巧）：
//! 1. 最小宏与多条规则  2. 重复 `$(...),*` / `+` / `?` 与尾逗号
//! 3. 片段说明符（expr ident ty tt pat literal block stmt item path lifetime vis meta）
//! 4. 卫生性（hygiene）  5. 递归 / 计数  6. 内部规则 `@inner`
//! 7. tt-muncher（逐个吃 token）  8. 生成 struct/impl（item 宏）
//! 9. `$crate` 与 `#[macro_export]`（本文件是 bin，只做说明）
//!
//! 试着改改：
//! 1. 调用 `my_vec![1, 2,, 3]`：报 "no rules expected `,`"。
//! 2. 把 `square!` 里的 `$x * $x` 写成不加括号版本并传 `1 + 2`：看 expr 片段如何避免运算符优先级问题。
//! 3. 在 `make_struct!` 里把 `$name:ident` 改成 `$name:expr`：编译报错（expr 不能当 struct 名）。
//! 4. 想看展开？见 docs/ch20-macros.md 的"看展开"一节（`cargo expand` 或 nightly `-Zunpretty=expanded`）。

use std::collections::HashMap;

// ---- 1. 最小宏 & 多规则（按顺序匹配，第一个匹配的生效）----
macro_rules! say {
    () => {
        println!("  (空调用)")
    };
    ($msg:expr) => {
        println!("  say: {}", $msg)
    };
    ($fmt:expr, $($arg:tt)*) => {
        println!(concat!("  say: ", $fmt), $($arg)*)
    };
}

// ---- 2. 重复：vec! 的简化版 ----
macro_rules! my_vec {
    () => { Vec::new() };
    // $(...),* 零或多个，逗号分隔；末尾再加 $(,)? 允许可选的尾逗号
    ($($x:expr),+ $(,)?) => {{
        let mut v = Vec::new();
        $( v.push($x); )+
        v
    }};
}

// hashmap!：键值对
macro_rules! hashmap {
    ($($k:expr => $v:expr),* $(,)?) => {{
        let mut m = HashMap::new();
        $( m.insert($k, $v); )*
        m
    }};
}

// ---- 3. 片段说明符一览 ----
macro_rules! show_fragments {
    (expr $e:expr) => {
        println!("  expr  -> {}", $e)
    };
    (ident $i:ident) => {
        println!("  ident -> {}", stringify!($i))
    };
    (ty $t:ty) => {
        println!("  ty    -> size_of = {}", std::mem::size_of::<$t>())
    };
    (pat $p:pat) => {{
        let v = 5;
        println!("  pat   -> 5 匹配 {} ? {}", stringify!($p), matches!(v, $p))
    }};
    (literal $l:literal) => {
        println!("  literal -> {}", $l)
    };
    (block $b:block) => {
        println!("  block -> {:?}", $b)
    };
    (stmt $s:stmt) => {
        $s;
        println!("  stmt  -> 已执行 `{}`", stringify!($s))
    };
    (path $p:path) => {
        println!("  path  -> {}", stringify!($p))
    };
    (lifetime $l:lifetime) => {
        println!("  lifetime -> {}", stringify!($l))
    };
    (tt $t:tt) => {
        println!("  tt    -> {}", stringify!($t))
    };
    (meta #[$m:meta]) => {
        println!("  meta  -> {}", stringify!($m))
    };
}
// item / vis：生成声明
macro_rules! make_struct {
    ($vis:vis struct $name:ident { $($fvis:vis $field:ident : $ty:ty),* $(,)? }) => {
        #[derive(Debug, Default)]
        #[allow(dead_code)]
        $vis struct $name { $($fvis $field: $ty),* }
        impl $name {
            // 生成一个"字段名列表"方法
            fn field_names() -> &'static [&'static str] { &[$(stringify!($field)),*] }
        }
    };
}
make_struct! {
    pub struct Config { pub host: String, port: u16 }
}
// item 片段：把任意条目原样复制两份，并给第二份加个前缀名——这里演示 item 捕获
macro_rules! with_doc_marker {
    ($($i:item)*) => { $($i)* };
}
with_doc_marker! {
    fn helper_a() -> u8 { 1 }
    fn helper_b() -> u8 { 2 }
}

// ---- 4. 卫生性：宏里定义的局部变量不会和调用处同名变量冲突 ----
macro_rules! using_a {
    ($e:expr) => {{
        let a = 42; // 宏内部的 a
        $e * a
    }};
}
// 但如果标识符是调用者传进来的，就能引用调用者的变量
macro_rules! double_it {
    ($v:ident) => {
        $v * 2
    };
}

// ---- 5. 递归：计数、求最大值 ----
macro_rules! count {
    () => { 0usize };
    ($head:tt $($tail:tt)*) => { 1usize + count!($($tail)*) };
}
macro_rules! max_of {
    ($x:expr) => { $x };
    ($x:expr, $($rest:expr),+) => {{
        let a = $x;
        let b = max_of!($($rest),+);
        if a > b { a } else { b }
    }};
}

// ---- 6. 内部规则：@ 开头的规则当"私有辅助函数" ----
macro_rules! calc {
    (@go $acc:expr ;) => { $acc };
    (@go $acc:expr ; + $n:literal $($rest:tt)*) => { calc!(@go ($acc + $n) ; $($rest)*) };
    (@go $acc:expr ; - $n:literal $($rest:tt)*) => { calc!(@go ($acc - $n) ; $($rest)*) };
    ($first:literal $($rest:tt)*) => { calc!(@go $first ; $($rest)*) };
}

// ---- 7. tt-muncher：一个迷你 DSL —— 解析 `key: value, key: value` ----
macro_rules! kv_log {
    () => {};
    ($k:ident : $v:expr $(, $($rest:tt)*)?) => {
        println!("  {} = {:?}", stringify!($k), $v);
        kv_log!($($($rest)*)?);
    };
}

// ---- 8. 生成多个函数 / enum 与 from_str ----
macro_rules! string_enum {
    ($name:ident { $($var:ident => $text:literal),+ $(,)? }) => {
        #[derive(Debug, Clone, Copy, PartialEq)]
        enum $name { $($var),+ }
        impl $name {
            fn as_str(&self) -> &'static str { match self { $(Self::$var => $text),+ } }
            fn parse(s: &str) -> Option<Self> { match s { $($text => Some(Self::$var),)+ _ => None } }
            const ALL: &'static [Self] = &[$(Self::$var),+];
        }
    };
}
string_enum!(Level { Debug => "debug", Info => "info", Warn => "warn" });

// ---- 9. 宏的定义顺序：文本顺序（宏必须先定义后使用）----
// 在库里导出：#[macro_export] 会把宏放到 crate 根；内部引用自家其它宏/函数要写 $crate::xxx，
// 这样即使用户 `use mycrate::mymacro;` 也能找到。

// 展开后的 `v.push(..)` 紧跟 Vec::new()，clippy 会建议用 vec![]；这里正是在演示宏如何生成它
#[allow(clippy::vec_init_then_push)]
#[allow(redundant_semicolons)] // show_fragments!(stmt ..) 里 `$s;` 对 `let` 会重复分号
fn main() {
    println!("== 1. 多条规则 ==");
    say!();
    say!("hello");
    say!("{} + {} = {}", 1, 2, 1 + 2);

    println!("== 2. 重复 ==");
    let v: Vec<i32> = my_vec![1, 2, 3,];
    let e: Vec<i32> = my_vec![];
    println!("  {v:?} {e:?}");
    let m = hashmap! { "a" => 1, "b" => 2 };
    let mut keys: Vec<_> = m.keys().collect();
    keys.sort();
    println!("  hashmap keys = {keys:?}");

    println!("== 3. 片段说明符 ==");
    show_fragments!(expr 1 + 2 * 3);
    show_fragments!(ident my_variable);
    show_fragments!(ty(u8, u32));
    show_fragments!(pat 1..=9);
    show_fragments!(literal "字面量");
    show_fragments!(block { 1 + 1 });
    show_fragments!(stmt let _z = 10);
    show_fragments!(path std::collections::HashMap);
    show_fragments!(lifetime 'a);
    show_fragments!(tt(1 + 2));
    show_fragments!(meta #[derive(Debug)]);
    let cfg = Config {
        host: "h".into(),
        port: 1,
    };
    println!(
        "  make_struct: {:?}, 字段 = {:?}",
        cfg,
        Config::field_names()
    );
    println!("  item 宏: {} {}", helper_a(), helper_b());

    println!("== 4. 卫生性 ==");
    let a = 1; // 调用者的 a
    println!(
        "  using_a!(a) = {}（用的是调用者的 a=1 乘以宏内 a=42）",
        using_a!(a)
    );
    let n = 21;
    println!("  double_it!(n) = {}", double_it!(n));

    println!("== 5. 递归 ==");
    println!("  count!(a b c d) = {}", count!(a b c d));
    println!("  max_of!(3, 9, 4) = {}", max_of!(3, 9, 4));

    println!("== 6. 内部规则 ==");
    println!("  calc!(10 + 5 - 3 + 1) = {}", calc!(10 + 5 - 3 + 1));

    println!("== 7. tt-muncher ==");
    kv_log!(name: "rust", year: 2015, ok: true);

    println!("== 8. 生成 enum ==");
    for l in Level::ALL {
        println!(
            "  {:?} -> {:?} -> {:?}",
            l,
            l.as_str(),
            Level::parse(l.as_str())
        );
    }
}
