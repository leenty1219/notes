//! # c01_env_info:我的程序运行在什么环境里?
//!
//! 运行:
//! - `cargo run -p lab --bin c01_env_info`
//! - `cargo run -p lab --bin c01_env_info -- 你好 world 123`(`--` 后面的内容传给程序本身)
//! - `cargo run -p lab --bin c01_env_info --release`(对比 debug 与 release 的差别)
//!
//! 对应文档:docs/ch01-getting-started.md(cargo build / run / --release 一节)
//!
//! ## 观察什么
//! - “编译期信息”来自宏(`env!`、`cfg!`),在编译时就被替换成了常量;
//!   “运行期信息”来自 `std::env`,每次运行都重新查询。
//! - `debug_assertions` 在 debug 构建里是 true,在 `--release` 里是 false。
//!   整数溢出检查、`debug_assert!` 都跟着它走。
//! - 可执行文件的位置:debug 在 `target/debug/`,release 在 `target/release/`。
//!
//! ## 试着改改
//! 1. 加 `--release` 再跑一次,看“构建模式”和可执行文件路径怎么变。
//! 2. 把 `env!("CARGO_PKG_NAME")` 改成 `env!("NOT_EXIST")`。
//!    预期:编译错误 `error: environment variable `NOT_EXIST` not defined at compile time`。
//!    `env!` 是编译期读取,变量不存在就直接编译失败;想要“可选”用 `option_env!`。
//! 3. 用 `std::env::args().nth(1).unwrap()` 取第 1 个参数,不传参数运行。
//!    预期:运行期 panic `called `Option::unwrap()` on a `None` value`(退出码 101)。
//! 4. 在命令行里先 `export MY_NAME=Ferris` 再运行,观察“环境变量”一节的变化。

use std::env;

fn main() {
    println!("[步骤1] 编译期就确定的信息(宏替换成了字面量)");
    // env! 在编译期读取环境变量。Cargo 在编译时会设置一批 CARGO_PKG_* 变量。
    println!("  包名         : {}", env!("CARGO_PKG_NAME"));
    println!("  版本         : {}", env!("CARGO_PKG_VERSION"));
    println!("  Rust 版次    : 2024(见 Cargo.toml 的 edition)");
    // env::consts 里是目标平台常量
    println!("  操作系统     : {}", env::consts::OS);
    println!("  CPU 架构     : {}", env::consts::ARCH);
    println!("  指针宽度     : {} 位(usize::BITS)", usize::BITS);
    // cfg! 展开成 true / false,可以像普通布尔值一样用
    let endian = if cfg!(target_endian = "little") {
        "小端"
    } else {
        "大端"
    };
    println!("  字节序       : {endian}");
    let mode = if cfg!(debug_assertions) {
        "debug(未优化,带溢出检查)"
    } else {
        "release(已优化,默认不检查溢出)"
    };
    println!("  构建模式     : {mode}");

    println!("[步骤2] 运行期才知道的信息(std::env)");
    // args() 的第 0 项是程序自己的路径,后面才是用户参数——和 C 的 argv 一样
    let args: Vec<String> = env::args().collect();
    println!("  args[0]      : {}", args[0]);
    println!("  用户参数个数 : {}", args.len() - 1);
    for (i, a) in args.iter().enumerate().skip(1) {
        println!("  args[{i}]      : {a}");
    }
    // current_exe 返回 Result,因为某些平台可能取不到
    match env::current_exe() {
        Ok(p) => println!("  可执行文件   : {}", p.display()),
        Err(e) => println!("  取可执行文件路径失败: {e}"),
    }
    match env::current_dir() {
        Ok(p) => println!("  当前目录     : {}", p.display()),
        Err(e) => println!("  取当前目录失败: {e}"),
    }

    println!("[步骤3] 环境变量");
    // var 返回 Result<String, VarError>:没设置就是 Err,不是空字符串
    match env::var("MY_NAME") {
        Ok(v) => println!("  MY_NAME      : {v}"),
        Err(e) => println!("  MY_NAME 没设置({e}),试试 `MY_NAME=Ferris cargo run ...`"),
    }
    // 用 cargo run 启动时,Cargo 会给子进程设 CARGO_MANIFEST_DIR 等变量;直接双击二进制则没有。
    println!(
        "  CARGO_MANIFEST_DIR(运行期)= {}",
        env::var("CARGO_MANIFEST_DIR")
            .unwrap_or_else(|_| "<不是通过 cargo run 启动的>".to_string())
    );
}
