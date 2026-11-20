//! # d05_tracing：用 tracing + tracing-subscriber 做结构化日志
//!
//! 运行：`cargo run -p lab-ext --bin d05_tracing`
//! 调级别：`RUST_LOG=debug cargo run -p lab-ext --bin d05_tracing`（本 demo 只支持单个级别）
//! 观察：同一个 span（`process_order`）里的事件会自动带上 span 的字段；
//!       `#[instrument]` 自动给函数开 span；未设置 RUST_LOG 时默认只显示 info 及以上。
//!
//! 试着改改：
//! 1. 设 `RUST_LOG=warn`，只会看到 warn/error。
//! 2. 把 `.with_target(false)` 改成 `.with_target(true)`，每行多出模块路径。
//! 3. 把 `#[instrument(skip(secret))]` 里的 skip 去掉：编译错误 E0277（`Secret` 没实现 Debug）。
//! 4. 把 `.init()` 前面的整条 subscriber 配置删掉：日志宏仍能编译，但没有订阅者，什么也不会输出。

use tracing::{debug, error, info, info_span, instrument, warn};

struct Secret(#[allow(dead_code)] String);

#[instrument(skip(secret))]
fn login(user: &str, secret: Secret) -> bool {
    debug!(len = secret.0.len(), "开始校验密码");
    let ok = user == "alice";
    if !ok {
        warn!("未知用户");
    }
    ok
}

#[instrument(level = "info", fields(total))]
fn process_order(id: u32, items: &[u32]) {
    let total: u32 = items.iter().sum();
    tracing::Span::current().record("total", total);
    info!(count = items.len(), "订单已汇总");
    if total > 100 {
        error!(total, "金额超过上限");
    }
}

fn main() {
    // lab-ext 的 tracing-subscriber 没开 `env-filter` feature，所以这里手动读 RUST_LOG（只支持单个级别）。
    // 真实项目：features = ["env-filter"]，然后 `.with_env_filter(EnvFilter::from_default_env())`，
    // 就能写 RUST_LOG=my_crate=debug,hyper=warn 这种按模块的过滤。
    let level = std::env::var("RUST_LOG")
        .ok()
        .and_then(|s| s.parse::<tracing::Level>().ok())
        .unwrap_or(tracing::Level::INFO);
    tracing_subscriber::fmt()
        .with_max_level(level)
        .with_target(false)
        .without_time() // 让演示输出稳定、好读
        .init();

    info!("程序启动");
    login("alice", Secret("pw".into()));
    login("mallory", Secret("pw".into()));
    process_order(1, &[10, 20, 30]);
    process_order(2, &[60, 70]);

    let span = info_span!("手动 span", job = "demo");
    let _enter = span.enter(); // guard 活着期间，所有事件都在这个 span 里
    info!("在手动 span 里");
}
