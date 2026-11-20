//! # e24 · anyhow：context 包装链、bail!/ensure!/anyhow!、chain()、downcast、{:#} 与 {:?}
//!
//! 运行：`cargo run -p lab-ext --bin e24_anyhow_context_chain`
//!
//! 观察什么：
//! - `.context()` / `.with_context(|| ..)` 同时用于 Result 和 Option，每一层都是包装，不替换原始错误；
//! - `err.chain()` 按从外到内的顺序遍历每一层；
//! - `downcast_ref::<ParseIntError>()` 可以穿透包装，取回最底层的原始错误类型；
//! - `{}` 只显示最外层；`{:#}` 把整条链用 `: ` 连成一行；`{:?}` 展示 `Caused by:` 多行格式。
//!   若设置了 `RUST_BACKTRACE`，`{:?}` 还会附加回溯，输出就不再稳定。
//!
//! 试着改改：
//! 1. 把 `parse_port` 里的 `.context(..)` 换成 `anyhow!(..)`，观察 `downcast_ref::<ParseIntError>()` 变成 None；
//! 2. 在 `parse_addr` 里去掉 `with_context` 那一层，观察 chain 少了哪一行；
//! 3. 把 `ensure!` 的上限改成 `< 1000`，用 `"1000"` 再跑一次，观察错误信息的变化；
//! 4. 把 `load` 的 `.context(..)` 去掉，观察 `{:?}` 的 `Caused by` 层数减少。

use anyhow::{Context, Result, anyhow, bail, ensure};
use std::num::ParseIntError;

fn step(title: &str) {
    println!("\n── {title} ──");
}

/// 最内层：解析端口数字并检查范围。
fn parse_port(raw: &str) -> Result<u16> {
    let n: u32 = raw.parse().context("端口不是合法数字")?;
    ensure!(n <= u32::from(u16::MAX), "端口 {n} 超出 0..=65535");
    Ok(u16::try_from(n)?)
}

/// 中间层：解析 "host:port"。
fn parse_addr(line: &str) -> Result<(String, u16)> {
    let (host, port) = line.split_once(':').context("缺少 ':' 分隔符")?;
    if host.is_empty() {
        bail!("主机名为空");
    }
    let port = parse_port(port).with_context(|| format!("无法解析 {line:?} 中的端口"))?;
    Ok((host.to_string(), port))
}

/// 外层：加载一整段配置，每行一个地址。
fn load(text: &str) -> Result<Vec<(String, u16)>> {
    text.lines()
        .map(parse_addr)
        .collect::<Result<Vec<_>>>()
        .context("加载服务器列表失败")
}

fn print_formats(err: &anyhow::Error) {
    println!("  Display：{err}");
    println!("  Alternate（{{:#}}）：{err:#}");
    println!("  Debug（{{:?}}）：");
    for line in format!("{err:?}").lines() {
        println!("    {line}");
    }
}

fn print_chain(err: &anyhow::Error) {
    for (i, layer) in err.chain().enumerate() {
        println!("  第 {i} 层：{layer}");
    }
}

fn main() -> Result<()> {
    step("1. 正常路径");
    let servers = load("127.0.0.1:8080\nlocal:443")?;
    println!("  解析得到 {servers:?}");

    step("2. 同一个错误的三种格式");
    let err = load("ok:80\nbad:port").unwrap_err();
    print_formats(&err);

    step("3. chain() 逐层遍历");
    print_chain(&err);

    step("4. downcast_ref 取回最底层的 ParseIntError");
    match err.downcast_ref::<ParseIntError>() {
        Some(pe) => println!("  原始错误类型 ParseIntError，kind = {:?}", pe.kind()),
        None => println!("  没有找到 ParseIntError"),
    }

    step("5. Option 上的 context");
    let empty: Option<&str> = None;
    let e = empty.context("没有任何服务器").unwrap_err();
    println!("  {e}");

    step("6. bail! / ensure! / anyhow!");
    println!("  bail!：{}", parse_addr(":80").unwrap_err());
    println!("  ensure!：{}", parse_port("70000").unwrap_err());
    let manual = anyhow!("自定义错误 code={}", 7);
    println!("  anyhow!：{manual}");

    Ok(())
}
