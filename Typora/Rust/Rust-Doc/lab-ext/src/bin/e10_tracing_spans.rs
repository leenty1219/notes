//! # e10 · tracing + tracing-subscriber：事件、span、字段、过滤、自定义 Layer
//!
//! 运行：`cargo run -p lab-ext --bin e10_tracing_spans`
//!
//! 与 `d05_tracing`（异步章节作者的演示）的区别：这里聚焦“同步代码里怎么打结构化日志”，
//! 并展示 subscriber 的几种配置；不用 `EnvFilter`（那需要 tracing-subscriber 的 `env-filter` 特性，
//! 本仓库未开启，文档里有 `ignore` 示例）。
//!
//! 观察什么：
//! - `tracing` 是“门面”（只负责发出事件/span），`tracing-subscriber` 负责“怎么显示”；
//! - 事件 `info!(user = 42, "msg")` 带结构化字段，而不是拼字符串；
//! - span 是“一段有开始和结束的时间”，在 span 里发生的事件自动带上 span 的字段（上下文）；
//! - `#[instrument]` 给函数自动开一个 span，参数自动变成字段；
//! - `tracing::subscriber::with_default` 能临时换 subscriber，适合演示和测试；
//! - 自定义 `Layer`：不改业务代码，就能统计/转发/导出（Prometheus、OpenTelemetry 都是这个思路）。
//!
//! 试着改改：
//! 1. 把第 1 步的 `with_max_level(Level::INFO)` 改成 `Level::TRACE`，观察多出哪些行；
//! 2. 给 `fn handle` 的 `#[instrument(skip(db))]` 去掉 `skip(db)`，观察编译错误 E0277
//!    （`db` 类型没实现 Debug，instrument 默认要把所有参数记成 Debug 字段）；
//! 3. 把第 2 步里的 `%name` 改成 `?name`，对比输出里字符串带不带引号（Display 无引号，Debug 带引号）；
//! 4. 在 span 外面发事件，对比有无 span 上下文前缀。

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use tracing::{Level, debug, error, info, info_span, instrument, trace, warn};
use tracing_subscriber::fmt::format::FmtSpan;
use tracing_subscriber::layer::{Context, SubscriberExt};
use tracing_subscriber::{Layer, Registry};

fn step(title: &str) {
    println!("\n── {title} ──");
}

/// 一个假的“数据库”，不实现 Debug：用来演示 `skip`。
struct Db {
    rows: u32,
}

/// `#[instrument]`：自动创建名为 `handle` 的 span，参数 `user_id`、`path` 自动成为字段。
/// - `skip(db)`：不记录 db；
/// - `fields(...)`：额外字段，`tracing::field::Empty` 表示“先占位，稍后 record”；
/// - `ret`：函数返回时自动发一条事件记录返回值；
/// - `err`：返回 Err 时自动发 ERROR 事件。
#[instrument(skip(db), fields(rows = db.rows, outcome = tracing::field::Empty), ret, err)]
fn handle(db: &Db, user_id: u64, path: &str) -> Result<u32, String> {
    debug!("开始处理");
    if path.ends_with("/admin") && user_id != 1 {
        // 稍后补记 span 上占位的字段
        tracing::Span::current().record("outcome", "denied");
        return Err(format!("用户 {user_id} 无权访问 {path}"));
    }
    tracing::Span::current().record("outcome", "ok");
    Ok(db.rows * 2)
}

/// 自定义 Layer：统计每个级别的事件数量。
#[derive(Clone, Default)]
struct CountLayer {
    counts: Arc<Mutex<BTreeMap<String, u32>>>,
}

impl<S: tracing::Subscriber> Layer<S> for CountLayer {
    // 每个事件都会调用；这里不输出任何东西，只计数
    fn on_event(&self, event: &tracing::Event<'_>, _ctx: Context<'_, S>) {
        let level = event.metadata().level().to_string();
        *self.counts.lock().unwrap().entry(level).or_insert(0) += 1;
    }
}

fn main() {
    // ───────────── 配置 A：最常见的 fmt subscriber，去掉时间戳，输出稳定 ─────────────
    let plain = tracing_subscriber::fmt()
        .with_max_level(Level::INFO) // 只放行 INFO 及以上；DEBUG/TRACE 在源头就被丢弃
        .without_time() // 不打印时间戳，便于对照输出
        .with_target(false) // 不打印 module path
        .with_ansi(false) // 不要颜色码
        .with_writer(std::io::stdout) // 默认写 stdout；生产里常写 stderr 或文件
        .finish();

    tracing::subscriber::with_default(plain, || {
        step("1. 各级别事件 + 级别过滤");
        error!("ERROR：需要立刻处理");
        warn!("WARN：可疑但能继续");
        info!("INFO：正常运行信息");
        debug!("DEBUG：这行不会出现，因为 max_level=INFO");
        trace!("TRACE：同上");

        step("2. 结构化字段：key = value / %Display / ?Debug");
        let name = "小明";
        let opts = vec![1, 2, 3];
        info!(user_id = 42, ratio = 0.75, "基础字段");
        info!(%name, ?opts, "% 用 Display，? 用 Debug"); // 注意 %name 无引号，?opts 是 Debug
        info!(user = %name, count = opts.len(), "字段可以改名、可以是表达式");
        info!(target: "audit", action = "login", "自定义 target，便于按目标过滤");

        step("3. span：上下文自动附加到里面的事件");
        let span = info_span!("request", req_id = 7, method = "GET");
        {
            let _guard = span.enter(); // guard 存活期间处于该 span 内
            info!("收到请求");
            let inner = info_span!("db_query", table = "users");
            inner.in_scope(|| {
                // 嵌套 span：输出里会出现 request{...}:db_query{...}:
                info!(rows = 3, "查询完成");
            });
            info!("响应已发送");
        } // guard 析构 → 退出 span
        info!("span 之外：没有前缀");

        step("4. #[instrument]：函数自动成为 span");
        let db = Db { rows: 21 };
        let _ = handle(&db, 1, "/home");
        let _ = handle(&db, 2, "/admin");

        step("5. span 里的字段一路带到事件上（多层调用）");
        let outer = info_span!("job", id = 99);
        outer.in_scope(|| {
            info!("job 开始");
            for step_no in 1..=2 {
                let _s = info_span!("step", step_no).entered(); // entered()：拿到会 drop 退出的 guard
                info!("执行中");
            }
            warn!("job 结束但有告警");
        });
    });

    // ───────────── 配置 B：记录 span 的创建/关闭事件（FmtSpan） ─────────────
    // FmtSpan::CLOSE 会输出 time.busy / time.idle，数值每次不同，演示里只打开 NEW，输出才稳定。
    let with_events = tracing_subscriber::fmt()
        .with_max_level(Level::DEBUG)
        .without_time()
        .with_target(false)
        .with_ansi(false)
        .with_span_events(FmtSpan::NEW)
        .with_writer(std::io::stdout)
        .finish();
    tracing::subscriber::with_default(with_events, || {
        step("6. FmtSpan::NEW：span 创建本身也成为一条日志");
        let db = Db { rows: 5 };
        let _ = handle(&db, 1, "/ping");
    });

    // ───────────── 配置 C：用 Layer 叠加行为（registry + layer） ─────────────
    // Registry 是“span 数据的存储”，Layer 是“插件”。fmt 本身也是一个 Layer。
    let counter = CountLayer::default();
    let layered = Registry::default().with(counter.clone()); // 只有计数，不输出
    tracing::subscriber::with_default(layered, || {
        step("7. 自定义 Layer：只计数，不输出");
        info!("a");
        info!("b");
        warn!("c");
        error!("d");
        debug!("e"); // Registry 本身不做级别过滤，DEBUG 也会被计数
    });
    println!("各级别事件数: {:?}", counter.counts.lock().unwrap());

    step("8. 没有任何 subscriber 时，tracing 调用几乎零成本且不输出");
    info!("这条没有 subscriber，什么都不会发生");
    println!("（上一行 info! 没有输出——这是库作者可以放心到处打点的原因）");

    step("9. 动态判断：避免为被过滤的日志做昂贵计算");
    tracing::subscriber::with_default(
        tracing_subscriber::fmt()
            .with_max_level(Level::INFO)
            .without_time()
            .with_ansi(false)
            .with_writer(std::io::stdout)
            .finish(),
        || {
            println!(
                "DEBUG 启用? {}   INFO 启用? {}",
                tracing::enabled!(Level::DEBUG),
                tracing::enabled!(Level::INFO)
            );
            if tracing::enabled!(Level::DEBUG) {
                debug!(dump = ?expensive_dump(), "昂贵的转储");
            }
        },
    );
}

fn expensive_dump() -> Vec<u32> {
    (0..1_000_000).collect()
}
