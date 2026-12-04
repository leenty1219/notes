//! # c14_cfg_and_env：cfg 条件编译与环境变量（编译期 vs 运行期）
//!
//! 运行：`cargo run -p lab --bin c14_cfg_and_env`
//! 带运行期变量：`C14_DEMO=hello cargo run -p lab --bin c14_cfg_and_env`
//!
//! 观察：
//!   - `#[cfg(target_os = ...)]`/`cfg!(...)` 描述的是“编译目标”。
//!   - `env!` 在**编译期**读取（缺失则编译失败），`option_env!` 编译期可选，
//!     `std::env::var` 在**运行期**读取。
//!
//! 试着改改：
//! 1. 把 `env!("CARGO_PKG_NAME")` 改成 `env!("NO_SUCH_VAR_XYZ")`：编译失败，
//!    报 “environment variable `NO_SUCH_VAR_XYZ` not defined at compile time”（无 E 编号）。
//! 2. 用 `C14_COMPILE=x cargo run ...` 编译后，再改成不带它的命令运行：
//!    option_env! 的值被固化进二进制（注意 cargo 对该变量未声明依赖，改变量后可能需要 touch 源文件才重编译）。
//! 3. 给 `cfg_attr` 那行换成 `#[cfg_attr(not(debug_assertions), derive(Debug))]`，
//!    在 dev 下再 `println!("{:?}", ...)` 会因缺少 Debug 编译失败，报 E0277。
//! 4. 把 `#[cfg(target_pointer_width = "64")]` 的两个函数同时留下，不加 not：E0428 重复定义。

use std::env;

// cfg_attr：条件满足时才附加后面的属性。这里仅 dev 下派生 Debug
#[cfg_attr(debug_assertions, derive(Debug))]
struct Probe(u8);

#[cfg(target_pointer_width = "64")]
fn width() -> &'static str {
    "64 位指针"
}
#[cfg(not(target_pointer_width = "64"))]
fn width() -> &'static str {
    "非 64 位指针"
}

#[cfg(unix)]
fn family() -> &'static str {
    "unix 家族（含 macOS/Linux）"
}
#[cfg(windows)]
fn family() -> &'static str {
    "windows 家族"
}
#[cfg(not(any(unix, windows)))]
fn family() -> &'static str {
    "其他"
}

fn main() {
    println!("== 1. 目标平台（cfg） ==");
    println!("步骤 1: target_os          = {}", env::consts::OS);
    println!("步骤 2: target_arch        = {}", env::consts::ARCH);
    println!("步骤 3: 指针宽度           = {}", width());
    println!("步骤 4: 平台家族           = {}", family());
    println!(
        "步骤 5: cfg!(target_os=\"macos\") = {}, cfg!(target_os=\"linux\") = {}",
        cfg!(target_os = "macos"),
        cfg!(target_os = "linux")
    );
    println!(
        "步骤 6: 大小端 = {}",
        if cfg!(target_endian = "little") {
            "little"
        } else {
            "big"
        }
    );

    println!("\n== 2. 编译期环境变量（Cargo 注入） ==");
    println!("步骤 7: CARGO_PKG_NAME    = {}", env!("CARGO_PKG_NAME"));
    println!("步骤 8: CARGO_PKG_VERSION = {}", env!("CARGO_PKG_VERSION"));
    println!(
        "步骤 9: CARGO_MANIFEST_DIR 是否以 lab 结尾 = {}",
        env!("CARGO_MANIFEST_DIR").ends_with("lab")
    );
    println!("步骤 10: CARGO_BIN_NAME   = {}", env!("CARGO_BIN_NAME"));

    println!("\n== 3. option_env!（编译期、可缺失）与 env::var（运行期） ==");
    println!(
        "步骤 11: option_env!(\"C14_COMPILE\") = {:?}",
        option_env!("C14_COMPILE")
    );
    match env::var("C14_DEMO") {
        Ok(v) => println!("步骤 12: 运行期 C14_DEMO = {v:?}"),
        Err(e) => println!("步骤 12: 运行期 C14_DEMO 读取失败：{e}（试试 C14_DEMO=hello 再运行）"),
    }
    // var_os 不要求 UTF-8，适合路径类变量
    println!("步骤 13: PATH 是否存在 = {}", env::var_os("PATH").is_some());

    println!("\n== 4. cfg_attr ==");
    #[cfg(debug_assertions)]
    println!(
        "步骤 14: dev 下 Probe 派生了 Debug：{:?}，字段 = {}",
        Probe(7),
        Probe(7).0
    );
    #[cfg(not(debug_assertions))]
    println!(
        "步骤 14: release 下 Probe 没有派生 Debug，值 = {}",
        Probe(7).0
    );
}
