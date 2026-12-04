//! # c02_read_line:猜数字第一步——读一行输入
//!
//! 运行:
//! - `cargo run -p lab --bin c02_read_line`                 (默认:用写死的“假键盘”,不会阻塞)
//! - `cargo run -p lab --bin c02_read_line -- --interactive` (真的从键盘读;连输两行,Ctrl-D 表示输入结束)
//!
//! 对应文档:docs/ch02-guessing-game.md(“Processing a Guess”一节)
//!
//! ## 观察什么
//! - `read_line` 是**追加**不是覆盖:第二次读之前不清空,字符串里就是两行连在一起。
//! - 返回值 `Ok(n)` 里的 n 是读到的**字节数**,包含结尾的 `\n`;中文一个字 3 字节。
//! - 输入结束(EOF)时返回 `Ok(0)`,而不是 Err。写循环读输入时,必须自己处理这种情况,
//!   否则会死循环。
//! - 键盘(`Stdin`)和 `&[u8]` 都实现了 `BufRead`,所以同一份代码两边都能跑。
//!   这也是以后给“读输入”的代码写测试的标准做法。
//!
//! ## 试着改改
//! 1. 删掉 `.expect("读取失败")`,只留 `reader.read_line(&mut guess);`。
//!    预期:编译**通过**但有警告 `warning: unused `Result` that must be used`。
//!    (本 demo 不允许带警告,所以你改完记得改回来。)
//! 2. 把 `&mut guess` 改成 `&guess`。预期:`error[E0308]: mismatched types`
//!    (expected `&mut String`, found `&String`)——immutable 引用不能让 read_line 修改字符串。
//! 3. 把 `let mut guess` 的 `mut` 删掉。预期:`error[E0596]: cannot borrow `guess` as mutable, as it is not declared as mutable`。
//! 4. 在第二次 `read_line` 之前加一行 `guess.clear();`,观察字符串内容的变化。
//! 5. 用 `--interactive` 运行,直接按 Ctrl-D,看 `n` 是不是 0。

use std::io::{self, BufRead};

fn main() {
    let interactive = std::env::args().any(|a| a == "--interactive");

    // [准备] 选择输入来源。
    // `&[u8]` 实现了 BufRead:一段内存里的字节,假装成键盘。b"..." 是字节串字面量。
    // `Box<dyn BufRead>` 的意思是“装在堆上的、某个实现了 BufRead 的东西”,
    // 编译期不关心具体是哪一种(第 18 章讲 trait 对象)。
    let fake_keyboard: &[u8] = b"42\n  7  \n";
    let mut reader: Box<dyn BufRead> = if interactive {
        println!("[模式] 交互:请在键盘上输入两行");
        Box::new(io::stdin().lock())
    } else {
        println!("[模式] 脚本:假键盘里有两行 \"42\\n\" 和 \"  7  \\n\"");
        Box::new(fake_keyboard)
    };

    println!("[步骤1] 创建可变的空 String");
    let mut guess = String::new();
    println!("  guess = {guess:?},长度 {}", guess.len());

    println!("[步骤2] 第一次 read_line");
    let n = reader.read_line(&mut guess).expect("读取失败");
    println!("  返回的 n = {n}(字节数,含换行)");
    println!("  guess   = {guess:?}  <- 注意结尾带着 \\n");

    println!("[步骤3] 第二次 read_line 不清空:新内容会追加在后面");
    let n = reader.read_line(&mut guess).expect("读取失败");
    println!("  返回的 n = {n}");
    println!("  guess   = {guess:?}");

    println!("[步骤4] 输入已经耗尽,再读一次会得到 Ok(0)(EOF,不是错误)");
    let n = reader.read_line(&mut guess).expect("读取失败");
    println!("  返回的 n = {n}");
    if n == 0 {
        println!("  n == 0:这是判断“输入结束”的标志");
    }

    println!("[步骤5] trim 去掉首尾空白(包括 \\n),然后才能 parse");
    // 先清掉前面追加的内容,只看一行
    guess.clear();
    let mut one_line: &[u8] = "  7  \n".as_bytes();
    one_line.read_line(&mut guess).expect("读取失败");
    println!("  trim 前 = {guess:?}");
    println!("  trim 后 = {:?}", guess.trim());

    println!("[步骤6] 中文输入:read_line 数的是字节,不是字数");
    let mut cn = String::new();
    let mut cn_input: &[u8] = "你好\n".as_bytes();
    let n = cn_input.read_line(&mut cn).expect("读取失败");
    println!("  \"你好\\n\" 的字节数 = {n}(2 个汉字 × 3 字节 + 1 个换行)");
}
