//! # i08_cow：`Cow<'_, str>`（Clone-on-Write，写时复制）
//!
//! 运行：`cargo run -p lab --bin i08_cow`
//!
//! 观察输出：
//! - 第 1 节：函数"大多数时候原样返回，少数时候要改"→ 返回 `Cow`，没改就零分配；
//! - 第 2 节：怎么判断到底是 `Borrowed` 还是 `Owned`：`matches!` / `ptr::eq`；
//! - 第 3 节：`to_mut()`（第一次写才复制）、`into_owned()`（拿走 String）；
//! - 第 4 节：结构体里存 `Cow<'static, str>`：字面量零分配，动态字符串也能放；
//! - 第 5 节：`String::from_utf8_lossy` 是标准库里最常见的 Cow 返回值；
//! - 第 6 节：`Cow<[T]>`。
//!
//! ## 试着改改
//! 1. 第 1 节 `escape_html` 里把 `Cow::Borrowed(input)` 改成 `Cow::Borrowed(&input.to_string())`
//!    → 编译错误 E0515（returns a value referencing data owned by the current function）。
//! 2. 第 3 节把 `let mut c: Cow<str> = ...` 的 `mut` 去掉再调用 `c.to_mut()`
//!    → 编译错误 E0596（cannot borrow `c` as mutable, as it is not declared as mutable）。
//! 3. 第 4 节：把 `Label` 里的 `Cow<'static, str>` 改成 `Cow<'_, str>` 或 `Cow<str>`（结构体字段不能省略/匿名生命周期）
//!    → 编译错误 E0106（missing lifetime specifier）。
//! 4. 观察：把第 2 节的 `let input = "no special chars";` 改成 `"<b>"`，"指针相同" 和 `matches!` 都变成 false。

use std::borrow::Cow;

// ============ 1. 典型场景：大多数输入不用改 ============
fn escape_html(input: &str) -> Cow<'_, str> {
    if input.contains(['<', '>', '&']) {
        // 需要改：分配新 String
        let mut out = String::with_capacity(input.len() + 8);
        for ch in input.chars() {
            match ch {
                '<' => out.push_str("&lt;"),
                '>' => out.push_str("&gt;"),
                '&' => out.push_str("&amp;"),
                c => out.push(c),
            }
        }
        Cow::Owned(out)
    } else {
        // 不需要改：借用原输入，零分配
        Cow::Borrowed(input)
    }
}

// 另一个常见例子：规范化换行——只有含 "\r\n" 才需要新建
fn normalize_newlines(s: &str) -> Cow<'_, str> {
    if s.contains('\r') {
        Cow::Owned(s.replace("\r\n", "\n"))
    } else {
        Cow::Borrowed(s)
    }
}

// 需要区分 Cow 的两个变体，所以只能收 &Cow（clippy::ptr_arg 建议的 &T 做不到）
#[allow(clippy::ptr_arg)]
fn kind<T: ?Sized + ToOwned>(c: &Cow<'_, T>) -> &'static str {
    match c {
        Cow::Borrowed(_) => "Borrowed（没分配）",
        Cow::Owned(_) => "Owned（分配了）",
    }
}

// ============ 4. 结构体里的 Cow<'static, str> ============
// 错误消息大多是字面量，偶尔需要拼接动态内容
#[derive(Debug)]
struct Label {
    text: Cow<'static, str>,
}

impl Label {
    fn fixed(text: &'static str) -> Self {
        Label {
            text: Cow::Borrowed(text),
        }
    }
    fn dynamic(text: String) -> Self {
        Label {
            text: Cow::Owned(text),
        }
    }
    // impl Into<Cow<'static, str>>：&'static str 和 String 都能传
    fn new(text: impl Into<Cow<'static, str>>) -> Self {
        Label { text: text.into() }
    }
}

fn main() {
    println!("== 1. 返回 Cow ==");
    for s in ["plain text", "<b>bold</b> & more"] {
        let r = escape_html(s);
        println!("{s:?} → {r:?}  [{}]", kind(&r));
    }

    println!("\n== 2. 判断是否发生了分配 ==");
    let input = "no special chars";
    let out = escape_html(input);
    // 借用时返回的指针就是输入的指针
    println!("指针相同？{}", std::ptr::eq(input.as_ptr(), out.as_ptr()));
    println!(
        "matches!(out, Cow::Borrowed(_)) = {}",
        matches!(out, Cow::Borrowed(_))
    );
    let t = normalize_newlines("a\r\nb");
    println!("normalize_newlines(\"a\\r\\nb\") = {t:?} [{}]", kind(&t));
    let t = normalize_newlines("a\nb");
    println!("normalize_newlines(\"a\\nb\")   = {t:?} [{}]", kind(&t));

    println!("\n== 3. to_mut / into_owned ==");
    let mut c: Cow<str> = Cow::Borrowed("abc");
    println!("初始：{} [{}]", c, kind(&c));
    c.to_mut().push_str("def"); // 第一次可变访问：克隆成 Owned
    println!("to_mut 后：{} [{}]", c, kind(&c));
    c.to_mut().push('!'); // 已经是 Owned，不再克隆
    let s: String = c.into_owned(); // Owned 直接取出；Borrowed 则会克隆
    println!("into_owned → {s:?}");
    let b: Cow<str> = Cow::Borrowed("借来的");
    let owned_from_borrowed: String = b.into_owned(); // 这里发生一次分配
    println!("Borrowed.into_owned → {owned_from_borrowed:?}");
    // Cow 自动 Deref 到 str：str 的方法都能直接调
    let c2 = Cow::Borrowed("Hello");
    println!("len={} upper={}", c2.len(), c2.to_uppercase());

    println!("\n== 4. 结构体字段 Cow<'static, str> ==");
    let a = Label::fixed("字面量");
    let b = Label::dynamic(format!("第 {} 号", 7));
    let c = Label::new("字面量 via Into");
    let d = Label::new(String::from("String via Into"));
    for l in [&a, &b, &c, &d] {
        println!("{:?} [{}]", l.text, kind(&l.text));
    }

    println!("\n== 5. from_utf8_lossy ==");
    let good = String::from_utf8_lossy(b"valid utf8");
    println!("{good:?} [{}]", kind(&good));
    let bad = String::from_utf8_lossy(&[b'a', 0xFF, b'b']); // 0xFF 不是合法 UTF-8
    println!("{bad:?} [{}]（非法字节被替换成 U+FFFD）", kind(&bad));

    println!("\n== 6. Cow<[T]> ==");
    let nums: [i32; 3] = [1, -2, 3];
    let fixed: Cow<[i32]> = if nums.iter().any(|&n| n < 0) {
        Cow::Owned(nums.iter().map(|n| n.abs()).collect())
    } else {
        Cow::Borrowed(&nums[..])
    };
    println!("{fixed:?} [{}]", kind(&fixed));
}
