//! # c14_doc_comments：文档注释的写法（14.2）
//!
//! 运行：`cargo run -p lab --bin c14_doc_comments`
//! 看文档：`cargo doc -p lab --bin c14_doc_comments --document-private-items --open`
//!
//! 这个文件顶部的 `//!` 是“内层文档注释”，描述它**所在的**项（这里是整个 crate/文件）。
//! 函数前的 `///` 是“外层文档注释”，描述它**后面的**项。两者都支持 Markdown。
//!
//! **重要事实**：`cargo test --doc` **只对库目标（lib）运行文档测试**，bin 目标里的
//! ```` ``` ```` 代码块不会被当成测试执行。要验证文档测试请看 docs/ch14-cargo-and-crates-io.md
//! 里 /tmp 沙盒库的演示。本文件展示的是文档注释的“格式惯例”。
//!
//! 试着改改：
//! 1. 运行 `cargo doc -p lab --bin c14_doc_comments --document-private-items`，
//!    打开 target/doc 下对应 HTML，对照源码找 `# Examples`、`# Panics` 渲染成了什么。
//! 2. 在 `[`area`]` 里改成不存在的名字 `[`aera`]`：`cargo doc` 报 `rustdoc::broken_intra_doc_links` 警告（无 E 编号）。
//! 3. 把 `/// ` 改成 `// `（普通注释）：文档里该函数的说明消失。
//! 4. 把 `divide` 里 `if b == 0` 的 panic 去掉但保留 `# Panics` 小节：编译无感，
//!    但文档就在说谎——这类问题 clippy 的 `missing_panics_doc`（pedantic）会帮你查。

/// 计算矩形面积。
///
/// 这一行是摘要（summary），会出现在模块的函数列表里，所以**第一句要短而完整**。
///
/// # Examples
///
/// ```
/// let area = 3 * 4;
/// assert_eq!(area, 12);
/// ```
///
/// 在库里，上面的代码块会被 `cargo test --doc` 编译并运行；
/// 想让某段只展示不运行，用 ```` ```ignore ````；只编译不运行用 ```` ```no_run ````。
fn area(w: u32, h: u32) -> u32 {
    w * h
}

/// 整数除法。
///
/// # Panics
///
/// 当 `b == 0` 时 panic。（约定：会 panic 的函数必须写 `# Panics`）
///
/// # Errors
///
/// 本函数不返回 `Result`，所以没有 `# Errors`。返回 `Result` 的函数用它说明何时返回 `Err`。
///
/// # Safety
///
/// 只有 `unsafe fn` 才写 `# Safety`，说明调用者必须保证的前提。
fn divide(a: i32, b: i32) -> i32 {
    if b == 0 {
        panic!("除数不能为 0");
    }
    a / b
}

/// 一个点。
///
/// 用 [`Point::origin`] 取得原点；也可以链接到别的项，比如 [`area`] 函数。
/// 方括号加反引号 `[`Name`]` 是“内部文档链接”（intra-doc link），
/// 不需要写相对 URL，rustdoc 自己解析。
#[derive(Debug)]
struct Point {
    /// 横坐标（字段也可以有文档）
    x: i32,
    /// 纵坐标
    y: i32,
}

impl Point {
    /// 返回原点 `(0, 0)`。
    fn origin() -> Self {
        Point { x: 0, y: 0 }
    }
}

fn main() {
    println!("== 1. 被文档注释的函数照常使用 ==");
    println!("步骤 1: area(3, 4) = {}", area(3, 4));
    println!("步骤 2: divide(7, 2) = {}", divide(7, 2));
    let p = Point::origin();
    println!("步骤 3: Point::origin() = {p:?}（x={}, y={}）", p.x, p.y);

    println!("\n== 2. 文档注释本质是 #[doc = \"...\"] 属性 ==");
    println!(
        "步骤 4: `/// 文字` 等价于 `#[doc = \" 文字\"]`，rustdoc 读取它生成 HTML；运行期不存在。"
    );
}
