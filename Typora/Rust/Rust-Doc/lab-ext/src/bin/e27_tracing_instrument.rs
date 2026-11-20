//! # e27 · tracing #[instrument] 与结构化字段格式
//!
//! 运行：`cargo run -p lab-ext --bin e27_tracing_instrument`
//!
//! 与 e10_tracing_spans / d05_tracing 的区别：这里只聚焦 `#[instrument]` 的参数控制
//! （skip / skip_all / fields / ret / err）以及事件字段的三种写法（key = value、%Display、?Debug）。
//! 使用全局 subscriber（`.init()`），因为 `#[instrument]` 会发到当前默认 subscriber。
//! 不使用 EnvFilter（本仓库未开启 env-filter 特性）。
//!
//! 观察什么：
//! - `#[instrument]` 为函数自动开一个 span，名字就是函数名，参数默认都记成字段（要求 Debug）；
//! - `skip(x)` 排除某些参数（例如密码，或没有 Debug 的类型）；`skip_all` 全部排除；
//! - `fields(k = expr)` 追加字段，表达式可以引用参数，`%` / `?` 同样适用；
//! - `err` 在返回 Err 时自动发一条 ERROR 事件；`ret` 在返回时记录返回值；
//! - `%value` 按 Display 输出（字符串无引号），`?value` 按 Debug 输出（字符串有引号）。
//!
//! 试着改改：
//! 1. 把 `login` 的 `skip(password)` 去掉，观察密码以明文出现在 span 字段里（这正是 skip 的用途）；
//! 2. 把 `sync_report` 里 `path = %path` 改成 `path = ?path`，对比字符串是否带引号；
//! 3. 把 main 里的 subscriber 级别改成 `Level::INFO`，观察 `sync_report` 的 span（`level = "debug"`）消失，
//!    而它里面的 `info!` 事件仍然输出，只是不再带 `sync_report:` 前缀；
//! 4. 给 `charge` 去掉 `err`，失败时只剩函数返回值里的 Err，没有自动的 ERROR 行。

use tracing::{Level, debug, info, instrument, warn};

fn step(title: &str) {
    println!("\n── {title} ──");
}

#[derive(Debug)]
struct Order {
    id: u32,
    amount_cents: u64,
}

/// `skip(password)`：密码不进入 span；`user` 用 Display 记录；`pw_len` 是表达式字段。
#[instrument(skip(password), fields(user = %user, pw_len = password.len()))]
fn login(user: &str, password: &str) -> bool {
    debug!("校验密码");
    let ok = password == "secret";
    if ok {
        info!("登录成功");
    } else {
        warn!(reason = "bad password", "登录失败");
    }
    ok
}

/// `skip_all`：所有参数都不记录，只靠 fields 里的字段说明上下文。
/// `err`：返回 Err 时自动发一条 ERROR 事件，内容是错误的 Display。
#[instrument(skip_all, fields(order_id = order.id), err)]
fn charge(order: &Order, balance_cents: u64) -> Result<u64, String> {
    if balance_cents < order.amount_cents {
        return Err(format!(
            "余额不足: 需要 {} 分，只有 {} 分",
            order.amount_cents, balance_cents
        ));
    }
    let left = balance_cents - order.amount_cents;
    info!(left, "扣款完成");
    Ok(left)
}

/// `ret`：返回值用 Debug 记录成一条事件。
#[instrument(skip(items), fields(count = items.len()), ret)]
fn total(label: &str, items: &[u64]) -> u64 {
    debug!(label = %label, "开始求和");
    items.iter().sum()
}

/// 同一段代码里三种字段写法对照。
#[instrument(level = "debug", skip_all)]
fn sync_report(path: &str, bytes: usize, tags: &[&str]) {
    info!(path = %path, bytes, "% 用 Display，字符串无引号");
    info!(?tags, "? 用 Debug，列表带结构");
    info!(path = ?path, "? 用于字符串时带引号");
}

fn main() {
    // 全局 subscriber：DEBUG 及以上都输出；去掉时间戳和 target，颜色关闭，输出稳定。
    tracing_subscriber::fmt()
        .with_max_level(Level::DEBUG)
        .without_time()
        .with_target(false)
        .with_ansi(false)
        .init();

    step("1. skip：不记录密码，fields 记录派生值");
    let ok = login("alice", "secret");
    println!("返回: {ok}");
    let bad = login("mallory", "guess");
    println!("返回: {bad}");

    step("2. err：返回 Err 时自动产生 ERROR 事件");
    let order = Order {
        id: 7,
        amount_cents: 1_500,
    };
    match charge(&order, 2_000) {
        Ok(left) => println!("扣款后余额: {left}"),
        Err(e) => println!("失败: {e}"),
    }
    match charge(&order, 1_000) {
        Ok(left) => println!("扣款后余额: {left}"),
        Err(e) => println!("失败: {e}"),
    }

    step("3. ret：记录返回值");
    let sum = total("订单金额", &[100, 250, 650]);
    println!("求和结果: {sum}");

    step("4. 字段写法：key = value / %Display / ?Debug");
    sync_report("/data/report.csv", 4096, &["daily", "sales"]);
}
