//! # c08_cow_str —— Cow<str>:能借就借,必须改才克隆
//!
//! 运行:`cargo run -p lab --bin c08_cow_str`
//!
//! 对应文档:docs/ch08-collections.md 的「Cow<str>」一节。
//!
//! ## 观察什么
//! - 输入不含非法字符时,返回的是 `Cow::Borrowed`(零分配);含非法字符时才是 `Cow::Owned`。
//! - 用指针比较(`as_ptr`)证明"借用版"真的没有拷贝。
//! - `String::from_utf8_lossy` 就是标准库里最常见的 Cow 返回者。
//!
//! ## 试着改改
//! 1. 把 `escape_html` 的返回类型改成 `String`(每次都分配),对比"没有特殊字符"时的指针。
//! 2. 对 Cow 调用 `.to_mut()` 前后观察 `is_borrowed`(第一次 to_mut 会克隆)。
//! 3. 把 `escape_html` 的返回类型改成 `String`,但保留里面的 `return Cow::Borrowed(input)`,
//!    看 **E0308**(Cow 不是 String)。体会"返回 Cow"才是让两条路径都合法的原因。
//! 4. 给 `Cow<str>` 加 `+ "x"`,看它如何工作(`Cow<str>` 实现了 `Add<&str>`)。

use std::borrow::Cow;

/// 转义 HTML:大多数输入没有特殊字符,这时不必分配新字符串
fn escape_html(input: &str) -> Cow<'_, str> {
    if !input.contains(['<', '>', '&']) {
        return Cow::Borrowed(input); // 零拷贝快路径
    }
    let mut out = String::with_capacity(input.len() + 8);
    for c in input.chars() {
        match c {
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '&' => out.push_str("&amp;"),
            _ => out.push(c),
        }
    }
    Cow::Owned(out) // 慢路径:确实改了,才拥有新数据
}

#[allow(clippy::ptr_arg)] // 为了演示,直接收 &Cow 看变体
fn kind<T: ?Sized + ToOwned>(c: &Cow<'_, T>) -> &'static str {
    match c {
        Cow::Borrowed(_) => "Borrowed(借用)",
        Cow::Owned(_) => "Owned(拥有)",
    }
}

fn main() {
    println!("【步骤 1】escape_html:有特殊字符才分配");
    let clean = "hello world";
    let dirty = "a < b && c > d";
    let r1 = escape_html(clean);
    let r2 = escape_html(dirty);
    println!("  {clean:?} => {r1:?} ({})", kind(&r1));
    println!("  {dirty:?} => {r2:?} ({})", kind(&r2));
    // 指针一致 = 同一块内存,说明确实没有拷贝
    println!(
        "  r1 与原串指针相同? {}",
        std::ptr::eq(r1.as_ptr(), clean.as_ptr())
    );

    println!("【步骤 2】Cow 当作 &str 使用(Deref)");
    println!(
        "  r2.len()={} r2.to_uppercase()={}",
        r2.len(),
        r2.to_uppercase()
    );
    let as_str: &str = &r2; // 自动 deref
    println!("  &Cow<str> -> &str : {as_str}");

    println!("【步骤 3】into_owned / to_mut:需要写入时才克隆");
    let mut c: Cow<str> = Cow::Borrowed("abc");
    println!("  初始: {}", kind(&c));
    c.to_mut().push_str("def"); // 第一次 to_mut:克隆成 Owned,之后直接改
    println!("  to_mut().push_str 后: {} => {c}", kind(&c));
    let owned: String = c.into_owned(); // Owned 直接给出;Borrowed 则克隆
    println!("  into_owned: {owned}");

    println!("【步骤 4】Cow 的常见来源");
    let lossy = String::from_utf8_lossy(b"ok bytes");
    println!("  from_utf8_lossy(合法)  : {} ({})", lossy, kind(&lossy));
    let lossy2 = String::from_utf8_lossy(&[b'o', b'k', 0xff]);
    println!("  from_utf8_lossy(非法)  : {} ({})", lossy2, kind(&lossy2));
    let from_lit: Cow<str> = "字面量".into(); // From<&str>
    let from_string: Cow<str> = String::from("堆上").into(); // From<String>
    println!(
        "  From<&str>/From<String>: {} / {}",
        kind(&from_lit),
        kind(&from_string)
    );
    let path_cow = std::path::Path::new("/tmp/a.txt").to_string_lossy();
    println!(
        "  Path::to_string_lossy  : {} ({})",
        path_cow,
        kind(&path_cow)
    );

    println!("【步骤 5】函数参数/返回值里怎么用");
    // 返回 Cow<'static, str> 是"错误消息 / 配置默认值"的常见套路:
    // 静态文案不分配,动态拼接才分配
    fn message(code: u32) -> Cow<'static, str> {
        match code {
            404 => Cow::Borrowed("not found"),
            500 => Cow::Borrowed("server error"),
            other => Cow::Owned(format!("unknown code {other}")),
        }
    }
    for code in [404, 500, 418] {
        let m = message(code);
        println!("  {code} => {m} ({})", kind(&m));
    }

    println!("【步骤 6】Cow<[T]> 同理");
    fn abs_all(input: &[i32]) -> Cow<'_, [i32]> {
        if input.iter().all(|&x| x >= 0) {
            Cow::Borrowed(input)
        } else {
            Cow::Owned(input.iter().map(|x| x.abs()).collect())
        }
    }
    let a = abs_all(&[1, 2, 3]);
    let b = abs_all(&[1, -2, 3]);
    println!("  [1,2,3]  => {a:?} ({})", kind(&a));
    println!("  [1,-2,3] => {b:?} ({})", kind(&b));

    println!("【步骤 7】Cow 相加");
    let s: Cow<str> = Cow::Borrowed("foo");
    let t = s + "bar"; // Borrowed + &str => Owned
    println!("  {t} ({})", kind(&t));
}
