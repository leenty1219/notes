//! # c07_packages_and_crates：包（package）、crate 与 Cargo 注入的编译期元信息
//!
//! 运行：`cargo run -p lab --bin c07_packages_and_crates`
//!
//! ## 观察什么
//! - 包（package）由 `Cargo.toml` 定义。本仓库的 `lab` 就是一个包，它的 `src/bin/` 下有很多个文件，每个都是独立的 binary crate。
//! - crate 是编译单元。本文件编译出的是一个 binary crate，crate 根就是这个文件。
//! - Cargo 在编译时通过环境变量把包名、版本号、crate 名、二进制名告诉源码，用 `env!` 读取。
//! - `module_path!()` 在 crate 根上返回 crate 名，它就是模块树的根（参见 c07_paths_and_use）。
//!
//! ## 试着改改
//! 1. 在文件里加一个 `mod inner { pub fn who() -> &'static str { module_path!() } }`，并在 `main` 里打印 `inner::who()`，观察输出 `c07_packages_and_crates::inner`。
//! 2. 把 `env!("CARGO_PKG_VERSION")` 改成 `env!("CARGO_PKG_VERSN")`（拼错）→ 编译错误：环境变量未在编译期定义。
//! 3. 把 `fn main` 改名为 `fn start` → 编译错误：`main` 函数找不到（binary crate 必须有 main）。

fn main() {
    println!("=== c07_packages_and_crates：包、crate 与编译期元信息 ===");
    println!(
        "  包名       CARGO_PKG_NAME    = {}",
        env!("CARGO_PKG_NAME")
    );
    println!(
        "  包版本     CARGO_PKG_VERSION = {}",
        env!("CARGO_PKG_VERSION")
    );
    println!(
        "  crate 名   CARGO_CRATE_NAME  = {}",
        env!("CARGO_CRATE_NAME")
    );
    println!(
        "  二进制名   CARGO_BIN_NAME    = {}",
        env!("CARGO_BIN_NAME")
    );
    println!(
        "  module_path!() = {}（crate 根的路径就是 crate 名）",
        module_path!()
    );

    println!("\n── 包、crate、目标（target）的关系 ──");
    println!(
        "  一个包 = 一份 Cargo.toml + 若干 crate。本仓库的包叫 `{}`。",
        env!("CARGO_PKG_NAME")
    );
    println!(
        "  本程序是包里的一个 binary crate，它的 crate 根是 src/bin/{}.rs。",
        env!("CARGO_BIN_NAME")
    );
    println!(
        "  同一个包里，src/bin/ 下的每个 .rs 文件、以及 src/bin/ 下带 main.rs 的目录，都各自是一个 binary crate。"
    );

    println!("\n── 包的规则（运行时不检查，供对照） ──");
    println!("  - 一个包最多一个 library crate（src/lib.rs）。");
    println!("  - 任意多个 binary crate：src/main.rs 是默认的，src/bin/*.rs 是额外的。");
    println!("  - crate 是编译和链接的最小单位；模块（mod）是 crate 内部的命名空间，见后续章节。");

    println!("\n=== 结束 ===");
}
