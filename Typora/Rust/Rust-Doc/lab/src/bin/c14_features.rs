//! # c14_features：Cargo feature 与 `#[cfg(feature = "...")]`（14.x 扩展）
//!
//! 运行（无 feature）：`cargo run -p lab --bin c14_features`
//! 运行（单个）：`cargo run -p lab --bin c14_features --features c14-verbose`
//! 运行（多个）：`cargo run -p lab --bin c14_features --features "c14-verbose,c14-fancy"`
//! 运行（蕴含）：`cargo run -p lab --bin c14_features --features c14-all`
//!
//! 观察：同一份源码，启用的 feature 不同，编译进去的代码不同；
//! 未启用的分支在编译期就被整个丢掉（甚至不需要通过类型检查之外的任何运行时判断）。
//!
//! 试着改改：
//! 1. 把 `c14-all` 改成不包含 `c14-fancy`（编辑 lab/Cargo.toml 的 [features]），
//!    观察 `--features c14-all` 的输出变化。
//! 2. 在 `#[cfg(feature = "c14-verbose")]` 里把 feature 名拼错成 `c14-verbos`：
//!    新版 rustc 会给出 `unexpected_cfgs` 警告（无 E 编号），提示你名字不在 Cargo.toml 里。
//! 3. 在 `fancy_banner` 的两个同名函数里删掉一个的 cfg 属性：编译报 E0428（重复定义）
//!    或者 E0425（找不到函数），取决于删哪个。
//! 4. 去掉 `#[cfg(...)]` 同时保留 `cfg!(...)` 的 if 分支：两个分支都会参与编译（类型检查），
//!    这是 `cfg!` 与 `#[cfg]` 的核心区别。

// 属性形式：不满足条件的项在编译期被整个移除，根本不存在
#[cfg(feature = "c14-fancy")]
fn fancy_banner(text: &str) -> String {
    format!("★★★ {text} ★★★")
}

#[cfg(not(feature = "c14-fancy"))]
fn fancy_banner(text: &str) -> String {
    format!("-- {text} --")
}

#[cfg(feature = "c14-verbose")]
fn log(msg: &str) {
    println!("  [verbose] {msg}");
}

// 没开 verbose 时 log 是空函数，调用点不用改，也不用到处写 cfg
#[cfg(not(feature = "c14-verbose"))]
fn log(_msg: &str) {}

fn main() {
    println!("== 1. 本次编译启用了哪些 feature ==");
    // cfg!() 是表达式，两个分支都会被类型检查，只是运行时选一个
    println!("步骤 1: c14-verbose = {}", cfg!(feature = "c14-verbose"));
    println!("步骤 2: c14-fancy   = {}", cfg!(feature = "c14-fancy"));

    println!("\n== 2. 行为随 feature 变化 ==");
    log("准备打印横幅");
    println!("步骤 3: {}", fancy_banner("hello features"));
    log("横幅打印完毕");

    println!("\n== 3. 编译期消息：env! 取 Cargo 注入的变量 ==");
    println!("步骤 4: 包名 = {}", env!("CARGO_PKG_NAME"));
}
