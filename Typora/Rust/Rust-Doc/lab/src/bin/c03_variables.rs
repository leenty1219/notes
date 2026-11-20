//! # c03_variables:变量、可变性、遮蔽、常量
//!
//! 运行:`cargo run -p lab --bin c03_variables`
//!
//! 对应文档:docs/ch03-common-concepts.md(3.1 变量与可变性)
//!
//! ## 观察什么
//! - `let` 默认不可变;`let mut` 才能再赋值。
//! - 遮蔽(shadowing)= 用 `let` 再声明一个同名新变量,可以换类型;`mut` 不能换类型。
//! - 内层块里的遮蔽,出了块就还原。
//! - 先声明后赋值(延迟初始化)是允许的,但编译器会确保“使用前一定已赋值”。
//! - 以 `_` 开头的变量名不触发“未使用”警告。
//!
//! ## 试着改改
//! 1. 在 [步骤1] 里把 `let x = 5;` 后面加一行 `x = 6;`。
//!    预期:`error[E0384]: cannot assign twice to immutable variable `x``。
//! 2. 把 [步骤3] 中 `let mut spaces` 那段改成 `spaces = spaces.len();`(不用 let)。
//!    预期:`error[E0308]: mismatched types`(expected `&str`, found `usize`)。
//! 3. 把 `const MAX_POINTS: u32 = 100_000;` 的类型标注删掉。
//!    预期:`error: missing type for `const` item`。
//! 4. 在 [步骤6] 里把 `let later: i32;` 之后、赋值之前先 `println!("{later}")`。
//!    预期:`error[E0381]: used binding `later` isn't initialized`。
//! 5. 把 `const SECONDS: u32 = 60 * 60 * 3;` 改成 `const SECONDS: u32 = std::env::args().count() as u32;`。
//!    预期:`error[E0015]: cannot call non-const function ...`(常量必须在编译期算出来)。

// 常量:全大写 + 下划线,必须标注类型,必须是编译期可求值的表达式。
// 可以写在任何作用域,包括全局。
const SECONDS_IN_THREE_HOURS: u32 = 60 * 60 * 3;
const MAX_POINTS: u32 = 100_000;

fn main() {
    println!("[步骤1] 不可变与可变");
    let x = 5;
    println!("  x = {x}(不可变,不能再赋值)");
    let mut y = 5;
    println!("  y = {y}");
    y = 6; // 同一个变量,新值
    println!("  y = {y}(mut 允许再赋值)");
    y += 1; // 复合赋值也要求 mut
    println!("  y += 1 之后 = {y}");

    println!("[步骤2] 遮蔽(shadowing):同名新变量");
    let z = 5;
    let z = z + 1; // 新的 z,值 6;旧的 z 被盖住
    {
        let z = z * 2; // 内层块里的 z,值 12
        println!("  内层 z = {z}");
    } // 内层 z 到此销毁
    println!("  外层 z = {z}(遮蔽只在内层块里生效)");

    println!("[步骤3] 遮蔽可以换类型,mut 不行");
    let spaces = "   "; // &str
    let spaces = spaces.len(); // usize —— 同名,类型变了
    println!("  spaces = {spaces}(现在是数字)");

    println!("[步骤4] 遮蔽的典型用法:一步步加工后冻结");
    let data = "  3,1,2  ";
    let data = data.trim(); // &str
    let mut data: Vec<u32> = data.split(',').map(|s| s.parse().unwrap()).collect(); // Vec<u32>,可变
    data.sort(); // 加工期间可变
    let data = data; // 再遮蔽一次,不带 mut:从这里开始不允许再改了
    println!("  data = {data:?}");
    // data.push(9); // 取消注释:error[E0596]: cannot borrow `data` as mutable

    println!("[步骤5] 常量");
    println!("  3 小时 = {SECONDS_IN_THREE_HOURS} 秒");
    println!("  MAX_POINTS = {MAX_POINTS}");
    // 常量没有固定内存地址(用到哪里就内联到哪里),不要对它取地址做文章。

    println!("[步骤6] 先声明后赋值(延迟初始化)");
    // clippy 会建议把声明和 if 合并成 `let later = if ... {1} else {2}`(更地道);
    // 这里故意写成“先声明后赋值”来演示这种语法
    #[allow(clippy::needless_late_init)]
    let later: i32;
    let flag = std::env::args().count() > 100; // 一般为 false
    if flag {
        later = 1;
    } else {
        later = 2; // 每条路径都必须恰好赋值一次
    }
    println!("  later = {later}");

    println!("[步骤7] 以下划线开头的名字:告诉编译器“我故意不用它”");
    let _unused = 123; // 不会有 unused variable 警告
    let _ = 456; // 单个下划线:值立刻丢弃,不绑定任何名字
    println!("  _unused 和 _ 都没有被使用,但没有警告");

    println!("[步骤8] 一次声明多个变量(解构)");
    let (a, mut b) = (1, 2);
    b += a;
    println!("  a = {a}, b = {b}");

    println!("[步骤9] 变量的作用域与重名");
    let name = "外层";
    {
        let name = "内层";
        println!("  块里:{name}");
    }
    println!("  块外:{name}");

    // 提醒:x 在上面只被读取,没有 mut,所以编译器很高兴
    println!("  (x 始终是 {x})");
}
