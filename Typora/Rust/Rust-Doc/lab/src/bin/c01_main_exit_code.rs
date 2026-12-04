//! # c01_main_exit_code:main 的几种写法与进程退出码
//!
//! 运行(每条之后立刻执行 `echo $?` 看退出码;用 cargo run 时 cargo 自己会报错并返回 101/1):
//! - `cargo run -p lab --bin c01_main_exit_code`            → 正常结束,退出码 0
//! - `cargo run -p lab --bin c01_main_exit_code -- --err`   → main 返回 Err,退出码 1
//! - `cargo run -p lab --bin c01_main_exit_code -- --code 42` → 自定义退出码 42
//! - `cargo run -p lab --bin c01_main_exit_code -- --panic` → panic,退出码 101
//!
//! 想直接看到程序自己的退出码,先构建再单独运行:
//! `cargo build -p lab --bin c01_main_exit_code && target/debug/c01_main_exit_code --code 42; echo $?`
//! (若设置了 CARGO_TARGET_DIR,把 target 换成那个目录)
//!
//! 对应文档:docs/ch01-getting-started.md(“Hello World 逐行拆解”里的 fn main)
//!
//! ## 观察什么
//! - 官方 Hello World 的 `main` 返回 `()`,但 `main` 也可以返回 `Result` 或 `ExitCode`。
//! - 返回 `Err(e)` 时,Rust 会把 `Error: {e:?}`(注意是 Debug 格式)写到 stderr,退出码为 1。
//! - panic 的退出码固定是 101,和 `Err` 的 1 不同,脚本里可以靠它区分。
//!
//! ## 试着改改
//! 1. 把 `main` 的返回类型改回默认的(删掉 `-> ...`),`?` 那行会报
//!    `error[E0277]: the `?` operator can only be used in a function that returns `Result` or `Option``。
//! 2. 把 `--code` 的参数改成 300,看退出码(提示:操作系统只保留低 8 位,300 变成 44)。
//! 3. 在 `Err` 分支里把 `Box<dyn Error>` 换成 `String`,观察 `Error: "..."` 带不带引号。
//! 4. 去掉 `use std::process::ExitCode;`。预期:`error[E0433]: cannot find type `ExitCode` in this scope`。

use std::error::Error;
use std::process::ExitCode;

// Result<ExitCode, Box<dyn Error>>:
// - Ok(ExitCode)    → 用这个退出码结束
// - Err(任何错误)   → 打印 "Error: ..." 到 stderr,退出码 1
// Box<dyn Error> 可以装下任何实现了 Error 的类型,这样 `?` 能转换各种错误。
fn main() -> Result<ExitCode, Box<dyn Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    println!("[步骤1] 收到的参数:{args:?}");

    match args.first().map(String::as_str) {
        Some("--err") => {
            println!("[步骤2] 即将返回 Err,Rust 会打印 `Error: ...` 并以退出码 1 结束");
            // "x".parse::<i32>() 会失败;`?` 把 ParseIntError 装箱成 Box<dyn Error> 后提前返回
            let n: i32 = "x".parse()?;
            println!("不会走到这里:{n}");
            Ok(ExitCode::SUCCESS)
        }
        Some("--code") => {
            let code: u8 = args
                .get(1)
                .ok_or("--code 后面要跟一个 0~255 的数字")? // &str 也能 `?` 成 Box<dyn Error>
                .parse()?;
            println!("[步骤2] 用退出码 {code} 结束");
            Ok(ExitCode::from(code))
        }
        Some("--panic") => {
            println!("[步骤2] 即将 panic,退出码会是 101");
            panic!("故意的 panic,用来演示退出码 101");
        }
        _ => {
            println!("[步骤2] 一切正常,退出码 0");
            Ok(ExitCode::SUCCESS)
        }
    }
}
