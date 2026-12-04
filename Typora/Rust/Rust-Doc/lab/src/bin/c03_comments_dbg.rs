//! # c03_comments_dbg:注释、文档注释、dbg! 与断言
//!
//! 运行:
//! - `cargo run -p lab --bin c03_comments_dbg`
//! - `cargo doc -p lab --bin c03_comments_dbg --no-deps --document-private-items --open`
//!   (把下面的 `///` / `//!` 渲染成网页)
//!
//! 对应文档:docs/ch03-common-concepts.md(3.4 注释)
//!
//! 这几行以 `//!` 开头的是**内部文档注释**(inner doc comment):描述“包含它的东西”——
//! 这里包含它的是整个文件(也就是这个 crate / 二进制)。
//! 通常只出现在文件最开头(`lib.rs` / `main.rs` / `mod.rs`)。
//!
//! ## 观察什么
//! - `dbg!` 把 **文件名:行号 + 表达式文本 + 值(Debug 格式)** 写到 **stderr**,并且把值原样返回,
//!   所以可以直接套在表达式外面而不改变程序行为。
//! - `dbg!` 会**拿走**参数的所有权(对非 Copy 类型);想继续用就 `dbg!(&x)`。
//! - 文档注释里的 ```rust 代码块会在 `cargo test` 时作为测试运行(第 11 章)。
//!
//! ## 试着改改
//! 1. 把文件开头块注释的最后一个 `*/` 删掉(只留一个闭合)。
//!    预期:`error[E0758]: unterminated block comment`(Rust 的块注释**可以嵌套**,C 不行,所以内层的 `*/` 只结束内层)。
//! 2. 把 `fn documented` 上面的 `///` 改成 `//`。重新跑 `cargo doc`,文档里这个函数的说明消失。
//! 3. 在文件中间(不是开头)写一行 `//! 迟到的文档`。
//!    预期:`error[E0753]: expected outer doc comment`。
//! 4. 把 `dbg!(&name)` 改成 `dbg!(name)`,然后在后面再用 `name`。预期:`error[E0382]: borrow of moved value: `name``。
//! 5. 把 `debug_assert!(1 + 1 == 2)` 改成 `debug_assert!(1 + 1 == 3)`,分别用 debug 与 `--release` 运行:
//!    debug 下 panic,release 下完全被去掉,什么都不发生。

/* 块注释 /* 可以嵌套 */ 仍然在外层注释里。
一般不推荐用,团队习惯是每行 `//`,因为方便单行切换。 */

/// 计算两个数的和。
///
/// 第一段是“摘要”,会显示在列表页里。后面可以写更详细的说明,支持 Markdown。
///
/// # 示例
///
/// ```
/// // 这段代码会被 `cargo test` 当作测试编译并运行
/// let sum = 2 + 3;
/// assert_eq!(sum, 5);
/// ```
///
/// # Panics
///
/// 这个函数不会 panic。(标准库习惯用 `# Panics` / `# Errors` / `# Safety` 这几个固定小标题)
fn documented(a: i32, b: i32) -> i32 {
    a + b
}

/// 文档注释可以写在结构体和字段上。
#[derive(Debug)]
struct Config {
    /// 监听端口
    port: u16,
    /// 是否启用调试输出
    debug: bool,
}

fn main() {
    // 单行注释:最常用。注释“为什么”,而不是“做了什么”。
    println!("[步骤1] 各种注释都不会出现在编译结果里");
    let x = 5; // 行尾注释
    let y = /* 块注释也可以出现在表达式中间 */ 6;
    println!("  x + y = {}", documented(x, y));

    println!("[步骤2] dbg! 的输出写到 stderr,带文件名和行号");
    // dbg! 返回传入的值,所以可以嵌在表达式里
    let a = 2;
    let b = dbg!(a * 3) + 1; // stderr 会出现 [src/bin/...:行号:列号] a * 3 = 6
    println!("  b = {b}");

    println!("[步骤3] dbg! 与所有权:传引用才不会把值“吃掉”");
    let name = String::from("Ferris");
    dbg!(&name); // 只借用
    println!("  name 仍可使用:{name}");

    println!("[步骤4] dbg! 可以一次传多个值,返回元组;也能打印结构体");
    let cfg = Config {
        port: 8080,
        debug: true,
    };
    dbg!(&cfg);
    let (p, d) = dbg!(cfg.port, cfg.debug);
    println!("  p = {p}, d = {d}");

    println!("[步骤5] dbg!() 不带参数:只打印“我走到这里了”的位置");
    dbg!();

    println!("[步骤6] 断言:assert! / assert_eq! / assert_ne! / debug_assert!");
    assert!(x < y, "x 应该小于 y,实际 x={x} y={y}");
    assert_eq!(documented(2, 2), 4);
    assert_ne!(x, y);
    debug_assert!(x < y); // 只在 debug 构建里检查;release 里整行被删除
    println!("  断言全部通过");

    println!("[步骤7] 其他有用的“占位”宏");
    println!("  todo!()          -> 还没写,运行到会 panic:not yet implemented");
    println!("  unimplemented!() -> 故意不实现,运行到会 panic:not implemented");
    println!("  unreachable!()   -> 逻辑上不可能到达,到了说明有 bug");
    println!("  这些宏的类型都是 `!`,可以放在任何需要返回值的位置,让代码先能编译通过");
    println!("  cfg!(debug_assertions) = {}", cfg!(debug_assertions));

    println!("[步骤8] 用 #[allow(...)] / #[expect(...)] 压住单个警告(注释以外的“标注”)");
    #[expect(unused_variables)] // 如果这个变量其实被用了,expect 自己会警告,比 allow 更诚实
    let temp = 1;
}
