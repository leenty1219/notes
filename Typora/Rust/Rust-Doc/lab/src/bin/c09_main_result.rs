//! # c09_main_result —— main 返回 Result、进程退出码、ExitCode、process::exit
//!
//! 运行(默认模式,成功退出):`cargo run -p lab --bin c09_main_result`
//! 其他模式(把模式名放在 `--` 之后):
//! - `cargo run -p lab --bin c09_main_result -- fail`      main 返回 `Err`,进程退出码 1
//! - `cargo run -p lab --bin c09_main_result -- custom`    返回自定义错误,看 Debug 格式的输出
//! - `cargo run -p lab --bin c09_main_result -- exitcode`  返回 `ExitCode::from(42)`
//! - `cargo run -p lab --bin c09_main_result -- exit`      调用 `process::exit(3)`,**不会**运行析构
//! - `cargo run -p lab --bin c09_main_result -- panic`     panic,退出码 101
//!
//! 对应官方:ch09-02 "Where to Use the ? Operator" 末尾的 `fn main() -> Result<(), Box<dyn Error>>`。
//! 对应文档:docs/ch09-error-handling.md 的「main 返回 Result 与退出码」一节。
//!
//! ## 观察什么
//! - 每个模式运行后立刻 `echo $?` 看退出码:成功 0;main 返回 `Err` 为 1;panic 为 101;exit(3) 为 3。
//! - main 返回 `Err(e)` 时,标准库打印的是 `Error: {e:?}`(**Debug** 格式,写到 stderr),
//!   所以给错误类型实现一个友好的 Debug 有时候是有意义的。
//! - `process::exit` 会立即终止进程,**不会**运行当前栈上的 `Drop`。
//!
//! ## 试着改改
//! 1. 把 `fn main() -> Result<(), Box<dyn Error>>` 改回 `fn main()`,`?` 会报 **E0277**。
//! 2. 为 `Pretty` 手写 `Debug`,让 `Error: ...` 这一行变得好读(这就是 anyhow/eyre 的做法)。
//! 3. 把 `ExitCode::from(42)` 改成别的数字,`echo $?` 验证;注意退出码只有 0..=255 有意义。
//! 4. 让 `main` 返回 `Result<(), String>`,对比输出里的引号(Debug 会给字符串加引号)。

use std::error::Error;
use std::fmt;
use std::process::{self, ExitCode};

struct Noisy(&'static str);
impl Drop for Noisy {
    fn drop(&mut self) {
        println!("  (drop {})", self.0);
    }
}

#[derive(Debug)]
struct Plain {
    code: i32,
}
impl fmt::Display for Plain {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "出错了,代码 {}", self.code)
    }
}
impl Error for Plain {}

/// 手写 Debug:main 返回 Err 时打印的就是这个,于是 `Error: ...` 变得可读
struct Pretty(String);
impl fmt::Debug for Pretty {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0) // 不加引号、不带结构体名
    }
}
impl fmt::Display for Pretty {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}
impl Error for Pretty {}

/// main 可以返回:`()`、`Result<(), E: Debug>`、`ExitCode`、`Result<ExitCode, E: Debug>`、`!` ……
/// 凡是实现了 `std::process::Termination` 的类型都行。
fn main() -> Result<ExitCode, Box<dyn Error>> {
    let mode = std::env::args().nth(1).unwrap_or_default();
    let _guard = Noisy("main 里的守卫");
    println!("模式 = {:?}", if mode.is_empty() { "默认" } else { &mode });

    match mode.as_str() {
        "fail" => {
            // ? 把 ParseIntError 转成 Box<dyn Error>,main 返回 Err => 退出码 1
            // stderr 会看到:Error: ParseIntError { kind: InvalidDigit }
            let _n: i32 = "abc".parse()?;
            unreachable!();
        }
        "custom" => {
            Err(Box::new(Plain { code: 7 }))
            // stderr: Error: Plain { code: 7 }   ← 用的是 Debug,不是 Display!
        }
        "pretty" => Err(Box::new(Pretty(
            "配置文件 app.toml 第 3 行缺少 `[server]`".into(),
        ))),
        "exitcode" => {
            println!("  返回 ExitCode::from(42)(drop 会正常运行)");
            Ok(ExitCode::from(42))
        }
        "exit" => {
            println!("  即将调用 process::exit(3):注意看不到 `drop main 里的守卫`");
            process::exit(3);
        }
        "panic" => {
            panic!("演示:panic 的退出码是 101");
        }
        _ => {
            println!("  一切正常,返回 Ok(ExitCode::SUCCESS)");
            println!("  提示:试试 fail / custom / pretty / exitcode / exit / panic 这几个模式");
            Ok(ExitCode::SUCCESS)
        }
    }
}
