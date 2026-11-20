# x03 · 社区常用 crate 速查

> 对应官方：[The Cargo Book：Specifying Dependencies](https://doc.rust-lang.org/cargo/reference/specifying-dependencies.html) ＋ [The Rust Book 第 14 章：More About Cargo and Crates.io](https://doc.rust-lang.org/book/ch14-00-more-about-cargo.html)（crate 的概念与发布），以及 [docs.rs](https://docs.rs)（每个 crate 的 API 文档）
>
> 配套演示（`cargo run -p lab-ext --bin <名字>`）：
> - serde：`e01_serde_basics`、`e02_serde_attrs`、`e03_serde_enums`、`e04_serde_custom`、`e05_serde_json_value`、`e26_serde_flatten_default`
> - clap：`e06_clap_derive`、`e12_minigrep_clap`
> - anyhow：`e07_anyhow_app`、`e24_anyhow_context_chain`
> - thiserror：`e08_thiserror_lib`、`e25_thiserror_source_chain`
> - tracing：`e10_tracing_spans`、`e27_tracing_instrument`、`d05_tracing`（`lab` 包里的同名演示见 x05）
> - regex：`e13_regex`、`e28_regex_replace_closure`
> - chrono：`e14_chrono`
> - itertools：`e13_itertools`、`e15_itertools`、`e29_itertools_chunk_windows`
> - rand：`e17_rand`
> - once_cell：`e18_lazy_statics`、`e22_once_cell_init`
> - bytes：`e19_bytes`
> - tokio：`e20_tokio_basic`、`e23_tokio_semaphore`；异步基础见第 17 章
> - rayon：`e16_rayon`
> - futures：`e21_futures_combinators`
> - proptest：`e11_proptest`
>
> 难度：入门到进阶　阅读时间：约 120 分钟（建议按需查阅，不必通读）

Rust 的标准库刻意保持小。很多你在别的语言里默认就有的东西（JSON、命令行解析、正则、日期、异步运行时），在 Rust 里是 crate。这一章做两件事：

1. 给出每个常用 crate 的定位、典型用法、替代品和坑。
2. 教你怎么评估一个 crate 能不能用，以及怎么读 docs.rs。

## 本章你会学到

- 30 多个常用 crate 各自解决什么问题
- 哪些 crate 有可运行演示，哪些只有文档说明
- 与 iOS 互操作相关的 crate：`uniffi`、`cbindgen`、`cxx`，以及 `staticlib` 的用法
- 如何评估一个 crate：维护状态、许可证、依赖体积、unsafe 使用、文档质量
- 如何读 docs.rs：页面结构、feature 标记、源码链接、`Cargo.toml` 片段

## 版本号说明

- 本仓库 `lab-ext` 用到的 crate，版本以根目录 `Cargo.lock` 为准。下表注明的版本是我读取 `Cargo.lock` 得到的，属于**已核实**。
- 其它 crate 没有在本仓库里锁定，写作时**没有联网核对 crates.io 的最新版本**，因此一律不写版本号，并标注 `[未核实版本]`。要用时请到 crates.io 或 docs.rs 查当前版本。
- 本章示例的 API 名称以 docs.rs 为准。标 `[未验证]` 的示例没有在本仓库编译过。

| crate | 本仓库锁定版本（`Cargo.lock`） |
|---|---|
| serde | 1.0.229 |
| serde_json | 1.0.154 |
| clap | 4.6.8 |
| anyhow | 1.0.104 |
| thiserror | 2.0.21 |
| tracing | 0.1.44 |
| tracing-subscriber | 0.3.23 |
| regex | 1.13.1 |
| chrono | 0.4.45 |
| itertools | 0.14.0 |
| rand | 0.9.5 |
| once_cell | 1.21.4 |
| bytes | 1.12.1 |
| tokio | 1.54.1 |
| rayon | 1.12.0 |
| proptest | 1.12.0 |
| futures | 0.3.34 |

---

## 1. 怎么引入一个 crate

```bash
cargo add serde --features derive     # 1.62 起内置，不需要 cargo-edit
cargo add tokio --features rt-multi-thread,macros
```

`Cargo.toml` 里的版本要求是 **semver 兼容范围**：

| 写法 | 含义 |
|---|---|
| `serde = "1"` | `>=1.0.0, <2.0.0`，最常用 |
| `serde = "1.0.229"` | 等同于 `^1.0.229`，即 `>=1.0.229, <2.0.0` |
| `serde = "=1.0.229"` | 精确锁定，极少需要 |

Cargo 的版本解析是按 semver 兼容范围取最新的，`Cargo.lock` 会记录实际选中的版本（见 x04 第 8 节）。

---

## 2. serde：序列化框架

### 定位

serde 是 Rust 的序列化**框架**，本身不负责具体格式。它通过 `#[derive(Serialize, Deserialize)]` 为类型生成代码，再由具体的格式 crate 处理 JSON、TOML、YAML、CBOR、MessagePack、bincode 等。

- 格式：`serde_json`、`toml`、`serde_yaml`（已停止维护，`[未核实状态]`，建议看它的 README 当前说明）、`ciborium`、`rmp-serde`、`postcard`（嵌入式、紧凑二进制）。
- 本仓库用的 JSON 格式是 `serde_json`。

### 何时用

- 需要把结构体和 JSON、配置文件、网络协议、磁盘格式互转。
- 希望序列化逻辑与业务类型分开，由属性控制字段名、默认值、跳过规则。

### 最小示例

演示见 `e01_serde_basics`。核心写法：

```rust,ignore
// 与 lab-ext/src/bin/e01_serde_basics.rs 中的 Person 相同
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, PartialEq)]
struct Person {
    name: String,
    age: u8,
    nickname: Option<String>,
}

fn main() -> Result<(), serde_json::Error> {
    let p = Person { name: "小明".into(), age: 18, nickname: None };
    let s = serde_json::to_string(&p)?;        // {"name":"小明","age":18,"nickname":null}
    let back: Person = serde_json::from_str(&s)?;
    assert_eq!(p, back);
    Ok(())
}
```

属性（`#[serde(rename_all = "camelCase")]`、`default`、`flatten`、`deny_unknown_fields` 等）见 `e02_serde_attrs` 与 `e26_serde_flatten_default`。

### 替代品与比较

- `miniserde`、`nanoserde`：更小、编译更快，但功能少。
- 手写解析：只有格式非常简单时值得。

### 坑

- `serde_json::Value` 适合“结构未知”的数据，但丢失类型信息；能定义结构体时优先用结构体（见 `e05_serde_json_value`）。
- `#[serde(deny_unknown_fields)]` 对严格校验有用，但会让未来增加字段的旧客户端失败。是否使用取决于协议是否要兼容前向。
- 时间类型默认序列化格式由具体 crate 决定，跨语言时要约定格式（例如 RFC 3339）。

---

## 3. clap：命令行参数解析

### 定位

clap 是最常用的命令行解析库。`derive` feature 让你用结构体描述参数，clap 生成解析、帮助文本和错误信息。

### 何时用

- 写的是有多个参数、子命令、帮助文本的命令行工具。
- 需要 shell 自动补全、环境变量回退（`env` feature）。

### 最小示例

演示见 `e06_clap_derive`，完整的小工具见 `e12_minigrep_clap`。

```rust,ignore
// 与 lab-ext/src/bin/e06_clap_derive.rs 同类
use clap::Parser;

#[derive(Parser, Debug)]
#[command(version, about = "问候工具")]
struct Cli {
    /// 要问候的人
    #[arg(short, long)]
    name: String,

    /// 次数
    #[arg(short, long, default_value_t = 1)]
    count: u8,
}

fn main() {
    let cli = Cli::parse();
    for _ in 0..cli.count {
        println!("你好，{}！", cli.name);
    }
}
```

### 替代品

- `argh`（Google，更小）、`pico-args`（零依赖，手写风格）、`lexopt`（最低层）。`[未核实状态]`
- 标准库的 `std::env::args()` 足够处理两三个位置参数，但没有帮助文本和错误处理。

### 坑

- 默认 `Parser` 派生会把 doc comment 当作帮助文本，所以注释要写给用户看。
- `env` feature 是独立开关：没开就没有 `#[arg(env = "...")]`，编译会报错。

---

## 4. anyhow 与 thiserror：错误处理

这两个 crate 经常一起用，但职责不同：

| crate | 面向 | 做什么 |
|---|---|---|
| `thiserror` | **库**的作者 | 用 derive 为自定义错误类型实现 `Display`、`Error`、`From` |
| `anyhow` | **应用**的作者 | 提供一个统一的 `anyhow::Error`，能包任何错误并附加上下文 |

规则：库返回具体的错误类型，让调用者能匹配；应用的 `main` 返回 `anyhow::Result`，只负责打印。

### 4.1 anyhow

演示见 `e07_anyhow_app`（基本用法）与 `e24_anyhow_context_chain`（上下文链、`bail!`、`ensure!`、`downcast_ref`）。

```rust,ignore
// 与 lab-ext/src/bin/e24_anyhow_context_chain.rs 同类
use anyhow::{Context, Result};

fn read_port(text: &str) -> Result<u16> {
    let port: u16 = text.trim().parse().context("端口必须是数字")?;
    Ok(port)
}

fn main() -> Result<()> {
    let port = read_port("80a")?;
    println!("端口 {port}");
    Ok(())
}
```

- `context` 与 `with_context` 给错误包一层说明，原始错误仍能通过 `chain()` 访问。
- `{:#}` 打印完整链，`{:?}` 在 `main` 返回错误时打印的格式不同。

替代品：`eyre` 与 `color-eyre`（见第 17 节）。

坑：`anyhow::Error` 会擦除类型，库里不要把它作为公开的错误类型返回，否则调用者无法匹配。

### 4.2 thiserror

演示见 `e08_thiserror_lib`（基本）与 `e25_thiserror_source_chain`（`#[source]`、`#[from]`、`transparent`）。

```rust,ignore
// 与 lab-ext/src/bin/e25_thiserror_source_chain.rs 同类
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("读取配置失败")]
    Io(#[from] std::io::Error),

    #[error("配置格式错误：{0}")]
    Parse(String),
}
```

- `#[from]` 让 `?` 自动转换。
- `#[source]` 指定哪个字段作为 `Error::source()` 的结果，用于错误链。

替代品：手写 `impl Error`（几十行，无依赖）。thiserror 2 与 1 的 API 基本一致，但依赖需要明确选择主版本。

坑：`#[error(transparent)]` 会把 `Display` 和 `source` 都转发给内部错误，中间层的上下文会消失。

---

## 5. tracing：结构化日志与追踪

### 定位

`tracing` 记录**事件**（event，如 `info!`）和**跨度**（span，如一次请求的生命周期）。事件带结构化字段。`tracing-subscriber` 负责把它们输出到终端或文件。

### 何时用

- 异步代码里，单纯的 `println!` 无法说明哪个请求的哪一步出了问题。
- 需要按级别、按模块过滤输出。

### 最小示例

演示见 `e10_tracing_spans`（span）、`e27_tracing_instrument`（`#[instrument]` 与字段格式）。

```rust,ignore
// 与 lab-ext/src/bin/e27_tracing_instrument.rs 同类
use tracing::{info, instrument};

#[instrument(skip(password))]
fn login(user: &str, password: &str) {
    info!(attempts = 1, "尝试登录");
}

fn main() {
    tracing_subscriber::fmt()
        .without_time()
        .with_target(false)
        .init();
    login("alice", "secret");
}
```

- `skip(password)` 阻止敏感字段进入日志，这是 `#[instrument]` 最常见的正确用法。
- `EnvFilter`（`RUST_LOG=debug` 那种过滤）需要 `tracing-subscriber` 的 `env-filter` feature。本仓库的 `lab-ext` 没有开启它，所以演示里用 `with_max_level` 代替。

### 替代品与配合

- `log` 是更老的门面（facade），只有“一条一条的消息”，没有 span。`env_logger` 是它的一个实现。
- `tracing` 也提供 `log` 兼容层（`tracing-log`），因此库用 `log` 也能被 `tracing` 收集。
- 生产环境的 OpenTelemetry 集成由 `tracing-opentelemetry`（`[未核实版本]`）完成。

### 坑

- 字段值默认用 `Debug`（`?`）或 `Display`（`%`）格式化。忘记 `%` 时，字符串会带引号。
- 高频日志在 `debug` 级别会拖慢程序。用 `tracing::enabled!` 或把字段计算放到日志调用内部。
- 日志里不要写密钥、令牌、个人信息。

---

## 6. regex：正则表达式

### 定位

`regex` 保证线性时间匹配，不使用回溯，因此不会因为恶意输入而指数级变慢。代价是不支持回溯引用（`\1`）和环视（lookahead/lookbehind）。

### 何时用

- 文本匹配、提取、替换，输入来自用户或文件。
- 需要快速匹配大量文本。

### 最小示例

演示见 `e13_regex`（基础）与 `e28_regex_replace_closure`（命名捕获组、闭包替换、`regex::escape`）。

```rust,ignore
// 与 lab-ext/src/bin/e28_regex_replace_closure.rs 同类
use regex::Regex;

fn main() -> Result<(), regex::Error> {
    let re = Regex::new(r"(?P<y>\d{4})-(?P<m>\d{2})-(?P<d>\d{2})")?;
    let s = "发布于 2026-11-17";
    if let Some(caps) = re.captures(s) {
        println!("年={} 月={} 日={}", &caps["y"], &caps["m"], &caps["d"]);
    }
    Ok(())
}
```

### 替代品

- `fancy-regex`：支持回溯引用和环视，代价是可能出现指数时间。`[未核实版本]`
- `regex-automata`：`regex` 底层，需要精细控制时使用。`[未核实版本]`

### 坑

- 把用户输入直接拼进正则会改变语义。要精确匹配字面量，用 `regex::escape`。
- `Regex::new` 很慢（需要编译）。循环里重复调用它是常见性能问题，应该放在 `once_cell`/`LazyLock` 中（见第 9 节）。

---

## 7. chrono：日期与时间

### 定位

`chrono` 提供 `NaiveDate`、`NaiveDateTime`（无时区）、`DateTime<Tz>`（带时区）、`Duration`，以及格式化与解析。

### 何时用

- 需要按日历计算（加一个月、同一天判断）。
- 需要解析或输出 RFC 3339 等格式。

### 最小示例

演示见 `e14_chrono`。

```rust,ignore
// 与 lab-ext/src/bin/e14_chrono.rs 同类
use chrono::{NaiveDate, Duration};

fn main() {
    let d = NaiveDate::from_ymd_opt(2026, 11, 17).expect("合法日期");
    let next_week = d + Duration::days(7);
    println!("{next_week}");          // 2026-11-24
}
```

### 替代品

- `time` crate：API 更小，与 chrono 的对比有诸多讨论。`[未核实版本]`
- `jiff`：较新的日期时间库，由 `ripgrep` 作者 BurntSushi 开发。`[未核实版本]`
- 标准库 `std::time::{Instant, SystemTime}`：只能做耗时测量与时间戳，不能做日历计算。

### 坑

- `NaiveDate` 与 `DateTime` 不能随意比较。时区转换要显式写。
- 本地时区依赖系统设置，在 CI 或容器中结果可能不同。测试时固定时区。
- 老版本 chrono 对 `localtime` 的处理有过安全公告，升级时看它的 changelog。`[未核实细节]`

---

## 8. itertools：迭代器扩展

### 定位

`Itertools` 是给所有迭代器加方法的扩展 trait，补充标准库没有的常用操作：`join`、`unique`、`chunk_by`、`tuple_windows`、`sorted_by_key`、`minmax` 等。

### 何时用

- 标准库写法需要多行，`itertools` 一行可以完成。
- 需要按相邻元素分组、取滑动窗口。

### 最小示例

演示见 `e13_itertools`、`e15_itertools`、`e29_itertools_chunk_windows`。

```rust,ignore
// 与 lab-ext/src/bin/e29_itertools_chunk_windows.rs 同类
use itertools::Itertools;

fn main() {
    let names = ["甲", "乙", "丙"];
    println!("{}", names.iter().join("、"));  // 甲、乙、丙

    let v = [1, 1, 2, 3, 3, 3];
    let groups: Vec<_> = v.iter().chunk_by(|x| **x).into_iter()
        .map(|(k, g)| (k, g.count()))
        .collect();
    println!("{groups:?}");
}
```

### 替代品

- 标准库迭代器加自己写的辅助函数。
- `std::iter` 里的 `chunks`（切片方法）和 `windows`（切片方法）覆盖了一部分需求。

### 坑

- `chunk_by` 只合并**相邻**相同的元素。要按全局分组，先排序。
- `Itertools` 的方法会消耗迭代器。`clone` 之后再用，或者先 `collect`。
- 方法名在不同版本间可能变化，写之前对照 docs.rs 的当前版本。

---

## 9. rand 与 once_cell

### 9.1 rand：随机数

rand 0.9 起，`thread_rng()` 改名为 `rng()`，`gen_range` 改名为 `random_range`。老教程里的写法会编译失败，见 `e17_rand` 的注释。

```rust,ignore
// 与 lab-ext/src/bin/e17_rand.rs 同类
use rand::Rng;

fn main() {
    let mut rng = rand::rng();
    let roll: u32 = rng.random_range(1..=6);
    println!("骰子：{roll}");
}
```

- 需要可复现的序列（测试、模拟）时，用 `rand::rngs::StdRng::seed_from_u64`。`StdRng` 的具体算法不保证跨版本稳定。
- 密码学用途请用 `OsRng` 或 `rand::rng()`（它是密码学安全的）。自己用 PRNG 生成密钥是错误做法。

替代品：`fastrand`（小而快，不是密码学安全）。`[未核实版本]`

### 9.2 once_cell：惰性初始化

`once_cell` 提供 `OnceCell`、`Lazy`。**标准库在 Rust 1.70 起有 `OnceLock`，1.80 起有 `LazyLock`**，多数场景可以直接用标准库。

```rust,ignore
// 与 lab-ext/src/bin/e22_once_cell_init.rs 同类
use std::sync::LazyLock;
use regex::Regex;

static DIGITS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\d+").unwrap());

fn main() {
    println!("{}", DIGITS.is_match("abc123"));
}
```

- 新代码优先 `std::sync::{OnceLock, LazyLock}`，减少依赖。
- `once_cell` 仍有用处：它的 `get_or_try_init` 等 API 对可失败的初始化有帮助（见 `e22_once_cell_init`），并且支持更早的 Rust 版本。`[未核实：标准库是否已有等价可失败初始化接口，以当前 std 文档为准]`

---

## 10. bytes：字节缓冲

### 定位

`bytes` 提供 `Bytes`（只读、可廉价克隆的共享切片）和 `BytesMut`（可增长的可写缓冲），以及 `Buf`、`BufMut` 两个 trait 用于读写。tokio、hyper 等网络库用它来避免拷贝。

### 何时用

- 网络协议解析、帧编码，需要零拷贝切分缓冲。
- 多个消费者需要共享同一段数据。

### 最小示例

演示见 `e19_bytes`。

```rust,ignore
// 与 lab-ext/src/bin/e19_bytes.rs 同类
use bytes::{Buf, BufMut, BytesMut};

fn main() {
    let mut buf = BytesMut::new();
    buf.put_u16(258);          // 大端写入两个字节
    buf.put_slice(b"hi");

    let mut r = buf.freeze();  // 变成只读的 Bytes
    println!("{}", r.get_u16()); // 258
    println!("{:?}", &r[..]);    // b"hi"
}
```

### 替代品

- `Vec<u8>` 与切片：标准库，够用时就用它。
- `zerocopy`、`bincode`：需要按结构体布局读写时使用。`[未核实版本]`

### 坑

- `Bytes::clone` 不复制数据，但会保持整块内存存活。持有很小的切片却很大的底层缓冲，会造成内存浪费。
- `get_u16` 等方法在数据不足时 panic。解析不可信输入时先用 `remaining()` 检查。

---

## 11. tokio：异步运行时

### 定位

Rust 的 `async fn` 只定义 future，需要运行时驱动。tokio 是最常用的运行时，提供任务调度、定时器、网络、通道、同步原语、阻塞任务池。

### 何时用

- 写网络服务、并发 IO。
- 需要 `spawn`、`select!`、超时、取消。

### 最小示例

演示见 `e20_tokio_basic`（速览）与 `e23_tokio_semaphore`（信号量限流）。异步原理见第 17 章。

```rust,ignore
// 与 lab-ext/src/bin/e20_tokio_basic.rs 同类
use std::time::Duration;

#[tokio::main]
async fn main() {
    let h = tokio::spawn(async {
        tokio::time::sleep(Duration::from_millis(10)).await;
        42
    });
    println!("结果 = {}", h.await.unwrap());
}
```

### 替代品

- `smol`：更小的运行时，依赖少。`[未核实版本]`
- `async-std`：API 与标准库相似，`[未核实维护状态]`，选型前查它的 README。
- `futures` 的 `block_on`（见第 12 节）：只能跑简单的 future，没有 IO 驱动，不适合服务端。

### 坑

- 持有 `std::sync::Mutex` 锁跨越 `.await` 会阻塞运行时线程。要跨 await 持锁，用 `tokio::sync::Mutex`；不跨 await 时，`std::sync::Mutex` 更快（tokio 文档也这样建议）。
- 阻塞代码（文件、CPU 密集、`std::thread::sleep`）放进 `spawn_blocking`。
- `#[tokio::main]` 需要 `macros` 与 `rt-multi-thread` feature。

---

## 12. rayon：数据并行

### 定位

rayon 把 `iter()` 换成 `par_iter()`，自动用线程池并行执行。它保证的是数据并行，不是任务并行（任务并行用 `rayon::join` 或 `scope`）。

### 何时用

- 对大量数据做相同的 CPU 密集计算。
- 每个元素的计算相互独立。

### 最小示例

演示见 `e16_rayon`。

```rust,ignore
// 与 lab-ext/src/bin/e16_rayon.rs 同类
use rayon::prelude::*;

fn main() {
    let v: Vec<u64> = (1..=1_000_000).collect();
    let sum: u64 = v.par_iter().map(|x| x * 2).sum();
    println!("{sum}");
}
```

### 替代品

- `std::thread::scope`：你自己控制线程数和划分。
- `tokio::task::spawn_blocking`：异步程序里的阻塞计算。

### 坑

- 数据很少或计算很轻时，线程调度的开销会超过收益。必须测量（见 x05）。
- `par_iter` 的结果顺序与输入顺序一致（对于 `collect`），但 `for_each` 的执行顺序不确定。
- 每个线程都要访问的共享状态，用 `Mutex` 会抵消并行收益。考虑用 `reduce` 或每线程局部累加。

---

## 13. futures：future 工具箱

### 定位

`futures` 提供 `Stream`、`FutureExt`、`StreamExt`、`join!`、`FuturesUnordered` 等工具，以及一个不依赖运行时的 `block_on`。它与运行时无关，适合写库。

### 最小示例

演示见 `e21_futures_combinators`。

```rust,ignore
// 与 lab-ext/src/bin/e21_futures_combinators.rs 同类
use futures::{StreamExt, stream};

fn main() {
    futures::executor::block_on(async {
        let v: Vec<i32> = stream::iter(1..=5).map(|x| x * x).collect().await;
        println!("{v:?}");
    });
}
```

### 坑

- `futures::executor::block_on` 没有 IO 驱动。涉及 tokio 的 future 不能直接在里面 `block_on`。
- `join!` 是并发不是并行：在同一个线程上轮流推进。

---

## 14. proptest：属性测试

### 定位

proptest 生成大量随机输入，验证性质（property）是否对所有输入成立。失败时自动缩小到最小反例。

演示见 `e11_proptest`（dev-dependency，只在测试里用）。

```rust,ignore
// 与 lab-ext/src/bin/e11_proptest.rs 同类
use proptest::prelude::*;

proptest! {
    #[test]
    fn reverse_twice_is_identity(v in proptest::collection::vec(any::<i32>(), 0..100)) {
        let mut w = v.clone();
        w.reverse();
        w.reverse();
        prop_assert_eq!(v, w);
    }
}
```

替代品：`quickcheck`（较老，`[未核实维护状态]`）、`arbitrary` + `libfuzzer`（模糊测试，见 x05）。

坑：proptest 的失败文件会写到 `proptest-regressions/`，要决定是否提交它。

---

## 15. 以下 crate 只有文档说明（未在本仓库运行）

> 以下每一节的代码块都标注 `rust,ignore`，并且**未在本仓库运行**。`[未核实版本]` 表示写作时没有联网核对版本。

### 15.1 reqwest：HTTP 客户端

- 定位：基于 hyper 的 HTTP 客户端，支持 async 与 blocking 两种 API。
- 何时用：调用外部 REST 接口。
- 替代品：`ureq`（同步、依赖少）、`hyper` 直接使用、`surf`（`[未核实维护状态]`）。
- 坑：默认 TLS 后端依赖系统库，交叉编译到 iOS 时要确认 TLS feature，`[未验证]`。

```rust,ignore
// 未在本仓库运行
#[tokio::main]
async fn main() -> Result<(), reqwest::Error> {
    let body = reqwest::get("https://example.com").await?.text().await?;
    println!("{}", body.len());
    Ok(())
}
```

### 15.2 axum：Web 框架

- 定位：基于 tokio、hyper、tower 的 Web 框架，用 extractor 与 `Router` 组织路由。
- 何时用：写 HTTP 服务。
- 替代品：`actix-web`、`warp`（`[未核实维护状态]`）、`poem`。
- 坑：处理函数的参数顺序有限制（body 提取器必须是最后一个）。第 21 章有 Web 服务器示例。

### 15.3 sqlx：数据库访问

- 定位：异步 SQL 工具箱，部分查询在编译期检查（需要数据库连接或离线元数据）。
- 何时用：Postgres、MySQL、SQLite 的异步访问。
- 替代品：`diesel`（同步为主，ORM 风格）、`sea-orm`。
- 坑：编译期检查需要 `DATABASE_URL` 或 `.sqlx` 离线数据，在 CI 里要处理。`[未验证]`

### 15.4 tower：服务抽象

- 定位：定义 `Service` trait 与中间件（`Layer`）模型，超时、限流、重试都是中间件。
- 何时用：写自己的中间件或与 axum、tonic 配合。
- 替代品：直接在处理函数里写逻辑。
- 坑：`Service` 的 `poll_ready` 语义容易用错，多数人应该只用现成的 layer。

### 15.5 uuid：UUID

- 定位：生成和解析 UUID，支持 v4（随机）、v7（时间有序）等。
- 何时用：需要全局唯一 ID。
- 替代品：`ulid`、`nanoid`。`[未核实版本]`
- 坑：feature 决定版本（`v4`、`v7`），没开就没有对应函数。

### 15.6 bitflags：位标志

- 定位：生成类型安全的位掩码类型，支持 `|`、`&`、`contains`。
- 何时用：一组可以组合的布尔开关。
- 替代品：手写 `u32` 常量加 `const fn`。
- 坑：bitflags 2.x 与 1.x 的宏语法不同，老代码迁移要看它的 changelog。`[未核实细节]`

### 15.7 strum：枚举工具

- 定位：通过 derive 生成枚举的 `Display`、`FromStr`、`IntoEnumIterator`。
- 何时用：枚举与字符串互转、遍历所有变体。
- 替代品：手写 `match`。
- 坑：派生的字符串格式受 `serialize_all` 等属性影响，要在测试里固定。

### 15.8 smallvec：栈上小向量

- 定位：元素少时存在栈上，超过阈值才分配到堆。
- 何时用：热路径上多数情况元素很少，并且测量确认分配是瓶颈（见 x05）。
- 替代品：`arrayvec`（固定容量，不溢出到堆）、`tinyvec`。`[未核实版本]`
- 坑：不能盲目替换 `Vec`。大多数场景没有收益，反而增加代码复杂度。

### 15.9 indexmap：保持插入顺序的 map

- 定位：哈希表，迭代顺序是插入顺序，并且支持按下标访问。
- 何时用：输出需要稳定顺序（例如生成配置文件）。
- 替代品：`BTreeMap`（按键排序）、标准库 `HashMap`（无序）。
- 坑：删除元素会改变下标，`swap_remove` 与 `shift_remove` 语义不同。

### 15.10 dashmap：并发哈希表

- 定位：分段锁的并发 `HashMap`，多线程读写时比单个 `Mutex<HashMap>` 冲突少。
- 何时用：多线程共享一个大表，读写都频繁。
- 替代品：`RwLock<HashMap>`（读多写少时够用）、`papaya`、`scc`。`[未核实版本]`
- 坑：持有 `dashmap` 的引用时不能再写同一分段，否则死锁。`[未验证]`

### 15.11 parking_lot：更快的锁

- 定位：`Mutex`、`RwLock`、`Condvar` 的替代实现，体积小，没有 poisoning。
- 何时用：锁竞争激烈，并且不需要 poison 语义。
- 替代品：标准库 `std::sync::Mutex`（新版本性能已经改善，`[未核实细节]`）。
- 坑：没有 poison 意味着 panic 之后锁仍可用，数据可能处于不一致状态。

### 15.12 crossbeam：并发工具

- 定位：无锁队列、scoped 线程、epoch 内存回收。
- 何时用：需要 `crossbeam-channel` 的多消费者通道，或无锁数据结构。
- 替代品：标准库 `mpsc`（单消费者）、`flume`。`[未核实版本]`
- 坑：无锁代码要用 `loom` 或严格测试，直接写容易出错。

### 15.13 nom：解析器组合子

- 定位：用函数组合写解析器，零拷贝，适合二进制和文本协议。
- 何时用：协议格式需要精确、高性能解析。
- 替代品：`winnow`（nom 作者的后续项目，`[未核实细节]`）、`pest`（PEG 语法文件）。
- 坑：错误信息对初学者不友好，调试时先用 `nom::error::VerboseError`。

### 15.14 image：图像处理

- 定位：读写 PNG、JPEG 等格式，基本的图像变换。
- 何时用：服务端生成或处理图片。
- 替代品：调用系统库（Core Image、ImageIO）通过 FFI，在 iOS 上通常更合适。
- 坑：解码大图会占用大量内存，要限制尺寸。

### 15.15 ratatui：终端 UI

- 定位：终端界面框架，`crossterm` 作为后端。
- 何时用：写 TUI 程序。
- 替代品：`cursive`。`[未核实版本]`
- 坑：终端的 raw mode 必须在退出时恢复，否则 shell 显示异常。

### 15.16 egui：即时模式 GUI

- 定位：即时模式（immediate mode）GUI，每帧重绘，可以嵌入游戏和工具。
- 何时用：工具界面、调试面板。
- 替代品：`iced`、`slint`、`tauri`（网页前端）。`[未核实版本]`
- 坑：即时模式对状态管理的习惯与 SwiftUI 差别很大，不要照搬声明式思路。

### 15.17 bevy：游戏引擎

- 定位：基于 ECS（entity-component-system）的游戏引擎。
- 何时用：2D、3D 游戏或交互式仿真。
- 替代品：`macroquad`、`godot-rust`。`[未核实版本]`
- 坑：版本更新快，破坏性变化多。关注它的迁移指南。`[未核实细节]`

### 15.18 wasm-bindgen：WebAssembly 与 JS 互操作

- 定位：生成 Rust 与 JavaScript 之间的绑定，`#[wasm_bindgen]` 标注导出函数。
- 何时用：Rust 编译到 `wasm32-unknown-unknown`，在浏览器里跑。
- 替代品：`wasm-pack` 打包工具、`js-sys`、`web-sys`（浏览器 API）。
- 坑：需要 `rustup target add wasm32-unknown-unknown`（见 x04 第 2 节），Homebrew 环境下无法加。`[未验证]`

```rust,ignore
// 未在本仓库运行
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}
```

### 15.19 pyo3：Python 扩展

- 定位：把 Rust 写成 Python 模块（`cdylib`），用 `#[pyfunction]`、`#[pyclass]` 导出。
- 何时用：Python 项目里需要高性能热点，或要复用 Rust 库。
- 替代品：`cffi`、`ctypes`（手写 C 接口）、`cython`。
- 坑：Python 版本与 ABI 要匹配，`maturin` 是常用的打包工具。`[未验证]`

### 15.20 uniffi：生成 Swift、Kotlin、Python 绑定（iOS 互操作的主力）

- 定位：Mozilla 开发的绑定生成器。用 proc macro（`#[uniffi::export]`）或 UDL 文件描述接口，生成 Swift、Kotlin、Python 等语言的绑定代码。
- 何时用：Swift App 要调用 Rust 写的业务逻辑（网络协议、加密、解析），并且想要类型化的接口，不想手写 C 头文件。
- 替代品：`cbindgen`（只生成 C 头，类型需要手工映射）、`swift-bridge`、`cxx`（C++，不直接面向 Swift）。
- 坑：
  - 生成的 Swift 代码与 Rust 库必须成对更新，版本对不上会运行时崩溃。`[未验证]`
  - 通过 `uniffi-bindgen` 生成代码需要安装对应版本的命令行工具，版本要与 crate 的 `uniffi` 版本一致。
  - 交叉编译到 `aarch64-apple-ios` 之前，必须先有这个 target 的标准库（见 x04 第 1、2 节）。

```rust,ignore
// 未在本仓库运行；Rust 侧示意
#[uniffi::export]
pub fn greet(name: String) -> String {
    format!("你好，{name}")
}

uniffi::setup_scaffolding!();
```

生成 Swift 绑定的典型命令（`[未验证]`，以 uniffi 文档为准）：

```bash
cargo run -p uniffi-bindgen -- generate --library target/aarch64-apple-ios/release/libmylib.a --language swift --out-dir generated/
```

### 15.21 cbindgen：生成 C 头文件（iOS 互操作的底层方案）

- 定位：扫描 Rust 代码中 `#[unsafe(no_mangle)] pub extern "C"` 的函数和 `#[repr(C)]` 类型，生成 `.h` 头文件。
- 何时用：需要一个纯 C 接口，让 Swift、Objective-C、C 直接调用。Swift 通过 bridging header 或 module map 导入。
- 替代品：`uniffi`（生成的接口更高层）、`cxx`（C++）。
- 坑：
  - 所有跨边界的函数必须是 `extern "C"`，参数类型必须是 C 兼容的（`#[repr(C)]`、指针、基本数值）。`String` 不能直接跨边界，要用 `*const c_char` 加释放函数，或者用 uniffi。
  - 内存所有权要在文档里写清楚：谁分配，谁释放。
  - Rust 2024 中 `#[no_mangle]` 要写成 `#[unsafe(no_mangle)]`。`[未验证]`

Rust 侧示意（未在本仓库运行）：

```rust,ignore
// 未在本仓库运行
use std::ffi::c_int;

#[unsafe(no_mangle)]
pub extern "C" fn rust_add(a: c_int, b: c_int) -> c_int {
    a + b
}
```

`cbindgen.toml` 最小示例与生成命令（`[未验证]`）：

```toml
# cbindgen.toml
language = "C"
include_guard = "MYLIB_H"
```

```bash
cbindgen --config cbindgen.toml --crate mylib --output include/mylib.h
```

### 15.22 cxx：Rust 与 C++ 互操作

- 定位：在 `#[cxx::bridge]` 里定义一组共享类型和函数，自动生成双向安全绑定。
- 何时用：Rust 与 C++ 之间要传字符串、向量、智能指针。
- 替代品：`bindgen`（从 C 头生成 Rust 声明，单向）、`autocxx`。`[未核实版本]`
- 坑：cxx 只面向 C++。Swift 调用 Rust 请用 uniffi 或 cbindgen。

### 15.23 criterion：基准测试

- 定位：统计驱动的基准测试框架，输出置信区间和历史对比。
- 何时用：比较两种实现的耗时，判断优化是否有效。
- 替代品：内置的 `cargo bench`（需要 nightly 的 `#[bench]`，stable 上通常用 `harness = false`）、`divan`。`[未核实版本]`
- 坑：基准要在 release 下跑，并且要用 `black_box` 防止编译器优化掉计算（见 x05）。

### 15.24 insta：快照测试

- 定位：把输出保存为快照文件，之后的测试对比快照是否变化。
- 何时用：输出较长、结构复杂（例如解析结果、渲染文本），手写期望值太麻烦。
- 替代品：手写 `assert_eq!`、`expect-test`。`[未核实版本]`
- 坑：快照变化时要人工审阅，`cargo insta review` 是它的交互工具。`[未验证]`

### 15.25 mockall：mock 对象

- 定位：用宏为 trait 生成 mock 实现，设定期望的调用和返回值。
- 何时用：单元测试里隔离外部依赖。
- 替代品：手写假实现、依赖注入。
- 坑：过度 mock 会让测试和实现耦合，重构时大量失败。优先用真实的小实现。

### 15.26 rstest：参数化测试

- 定位：用 `#[rstest]` 和 `#[case]` 生成多组测试用例，支持 fixture。
- 何时用：同一逻辑需要很多输入组合。
- 替代品：循环里调用同一断言，或 proptest（属性测试，见第 14 节）。
- 坑：fixture 的生命周期与依赖注入方式需要习惯。`[未验证]`

### 15.27 cargo-nextest：测试运行器

- 定位：`cargo test` 的替代运行器。每个测试在独立进程里跑，输出更清楚，支持分组、重试和 JUnit 报告。
- 何时用：测试多、需要在 CI 里生成报告。
- 安装：`cargo install cargo-nextest --locked`（本机未安装，`[未验证]`）。
- 坑：文档测试（doctest）不由 nextest 运行，仍需要 `cargo test --doc`。

### 15.28 color-eyre：彩色错误报告

- 定位：基于 `eyre` 的错误报告，带颜色、回溯和代码片段。
- 何时用：命令行工具的错误输出想更友好。
- 替代品：`anyhow`（本章第 4 节，输出简单）、`miette`（诊断风格的错误输出）。`[未核实版本]`
- 坑：需要在 `main` 最前面调用 `color_eyre::install()`，忘记则没有效果。`[未验证]`

### 15.29 log 与 env_logger：传统日志

- 定位：`log` 是门面，库只调用 `log::info!` 等宏；`env_logger` 是一个实现，用 `RUST_LOG` 控制级别。
- 何时用：维护已经使用 `log` 的老项目，或者只需要简单的文本日志。
- 替代品：`tracing`（本章第 5 节）。
- 坑：`env_logger::init()` 只能调用一次，多次调用会 panic。`[未验证]`

### 15.30 config 与 dotenvy：配置加载

- `config`：分层读取配置（文件、环境变量、默认值），支持 TOML、JSON、YAML。替代品：`figment`。`[未核实版本]`
- `dotenvy`：读取 `.env` 文件到环境变量。它是 `dotenv` 的维护分支。`[未核实细节]`
- 坑：`.env` 文件含有密钥时要加入 `.gitignore`。

---

## 16. iOS 互操作路线

Rust 代码进入 iOS App 通常有三条路线：

| 路线 | 工具 | 产物 | 适合 |
|---|---|---|---|
| 类型化绑定 | `uniffi` | Swift 源码 + 静态库 | 业务逻辑，接口不多，希望 Swift 侧像调用 Swift 一样 |
| C 接口 | `cbindgen` + `extern "C"` | `.h` 头文件 + 静态库 | 接口很小，或已有 C 接口，或需要精确控制内存 |
| C++ 接口 | `cxx` | C++ 头 + 静态库 | 需要和 C++ 库一起用（Swift 仍需经过 C 接口） |

共同的构建要求：

1. Cargo.toml 中 `crate-type = ["staticlib"]`（需要静态链接进 App 时）。
2. 为 `aarch64-apple-ios`（真机）与 `aarch64-apple-ios-sim`（模拟器）分别编译。
3. 用 `xcodebuild -create-xcframework` 打包（见 x04 第 17 节）。
4. 确认 Rust 库没有依赖 App 不提供的系统库。

```toml
# 库的 Cargo.toml（示意，[未验证]）
[lib]
crate-type = ["staticlib", "cdylib"]
```

- `staticlib` 生成 `.a`，适合 iOS 静态链接。
- `cdylib` 生成动态库，iOS 上通常不用，但 uniffi 的 bindgen 常需要它读取元数据。`[未验证]`

> ⚠️ 坑：本机 Homebrew 的 Rust 没有 iOS 标准库（见 x04 第 1 节）。在没有 rustup 的情况下，上面所有 iOS 交叉编译命令都无法执行。这一节的命令全部标注为 `[未验证]`。

---

## 17. 其它值得知道的 crate

- `eyre`：`anyhow` 的分支，可定制错误报告。`[未核实版本]`
- `miette`：诊断风格的错误输出，适合编译器式的错误提示。`[未核实版本]`
- `thiserror` 与 `anyhow` 的组合见第 4 节。
- `serde_with`：给 serde 补充更多适配器。`[未核实版本]`
- `url`：URL 解析（`Url::parse`）。`[未核实版本]`
- `semver`：解析与比较语义版本号。`[未核实版本]`
- `tempfile`：临时文件与目录，测试中常用。`[未核实版本]`

---

## 18. 如何评估一个 crate

在把它加进 `Cargo.toml` 之前，逐项看：

1. **维护状态**：最近一次发布时间、Issue 和 PR 是否有人回应、是否有 RustSec 公告（`cargo audit`，见 x04）。
2. **许可证**：`MIT`、`Apache-2.0` 等常见许可证通常可用；`GPL` 要看你的项目是否能接受。`cargo deny check licenses` 可以自动检查（x04 第 4.2 节）。
3. **依赖体积与数量**：`cargo tree -p <新crate>` 看它带入多少依赖。依赖越多，编译越慢，供应链风险越大。
4. **unsafe 使用**：`cargo geiger` 可以统计 unsafe 代码（`[未验证]`）。大量 unsafe 的库要读关键部分的注释。
5. **MSRV**：`Cargo.toml` 的 `rust-version` 字段，或 README 中的说明。你的工具链版本要满足它。
6. **文档质量**：docs.rs 上是否有示例、模块级说明、feature 标注。
7. **测试与 CI**：仓库里是否有测试，是否在多个平台上跑。
8. **替代品**：至少找一个对比，确认它是当前主流，而不是历史遗留。
9. **小实验**：写一个十行的程序在本地跑通，再决定是否深入。

> 💡 小知识：`cargo add <crate>` 之后，`cargo tree -i <crate>` 会显示它被谁依赖。很多时候你只是需要它的一个小函数，此时手写可能更合适。

---

## 19. 如何读 docs.rs

一个典型的 docs.rs 页面（以 `https://docs.rs/serde` 为例）：

- **左侧边栏**：模块列表。`serde::de`、`serde::ser` 是反序列化与序列化的入口。
- **顶部版本选择器**：默认是最新版。要看你锁定的版本，把 URL 换成 `docs.rs/<crate>/<版本>/<crate>/`。
- **Feature 标签**：API 旁边的小标签（例如 `available on crate feature derive only`）表示它需要某个 feature 才存在。
- **Re-exports**：`pub use` 的项在哪个模块可见，决定了你怎么 `use`。
- **源码链接**：每个项都能点进源码，确认行为，比读文档可靠。
- **示例（Examples）**：在项的文档里，以 `# Examples` 标题出现的代码块可以直接复制。它们在 `cargo test --doc` 时会被编译运行。

读文档的顺序建议：

1. 先看 crate 首页的概述与示例。
2. 找到你要用的入口类型（通常是一个结构体或一个函数）。
3. 看它的 `Errors`、`Panics`、`Safety` 段落（这些段落说明失败与不安全条件）。
4. 需要细节时点进源码。

```text
docs.rs 上 Errors 段落的写法示例：
# Errors
如果输入不是合法的 UTF-8，返回 `Err(Utf8Error)`。
```

> ⚠️ 坑：docs.rs 显示的是你所选版本的文档，不是你代码里实际使用的版本。以 `Cargo.lock` 为准确认版本。

---

## 速查表

| 想做什么 | 用哪个 crate | 见哪一节 |
|---|---|---|
| JSON 与结构体互转 | serde + serde_json | 2 |
| 解析命令行参数 | clap | 3 |
| 应用里统一错误 | anyhow | 4.1 |
| 库里定义错误类型 | thiserror | 4.2 |
| 结构化日志与 span | tracing | 5 |
| 正则匹配与替换 | regex | 6 |
| 日期时间计算 | chrono | 7 |
| 迭代器扩展方法 | itertools | 8 |
| 随机数 | rand | 9.1 |
| 惰性初始化 | std::sync::LazyLock（或 once_cell） | 9.2 |
| 高效字节缓冲 | bytes | 10 |
| 异步运行时 | tokio | 11 |
| 数据并行计算 | rayon | 12 |
| 属性测试 | proptest | 14 |
| HTTP 客户端 | reqwest | 15.1 |
| Web 服务 | axum | 15.2 |
| 数据库访问 | sqlx | 15.3 |
| 生成 Swift 绑定 | uniffi | 15.20、16 |
| 生成 C 头文件 | cbindgen | 15.21、16 |
| Rust 与 C++ 互操作 | cxx | 15.22 |
| 基准测试 | criterion | 15.23 |
| 快照测试 | insta | 15.24 |
| 测试运行器 | cargo-nextest | 15.27 |
| 读取配置与 .env | config、dotenvy | 15.30 |

## 常见编译错误

```text
error[E0599]: no method named `par_iter` found for struct `Vec<u64>` in the current scope
help: trait `IntoParallelRefIterator` which provides `par_iter` is implemented but not in scope
```

含义：`rayon::prelude::*` 没有导入。这是 `use rayon::prelude::*;` 漏写的典型情况。

```text
error[E0432]: unresolved import `thiserror`
```

含义：`Cargo.toml` 没有声明该依赖，或者 `use` 的路径写错。

```text
error: failed to select a version for the requirement `thiserror = "^3"`
```

含义：请求的主版本在 crates.io 上不存在，先到 docs.rs 或 crates.io 核对。

```text
error[E0433]: failed to resolve: use of undeclared crate or module `chrono`
```

含义：忘记 `cargo add chrono`，或 `chrono` 与 `[dependencies]` 所在的包不一致（工作区中常见）。

## 动手实验

1. 运行 `cargo tree -p lab-ext -i serde`，看 `serde` 被哪些包依赖。
2. 运行 `cargo run -p lab-ext --bin e28_regex_replace_closure`，对照 `regex` 一节的说明，解释输出。
3. 在 docs.rs 上打开 `https://docs.rs/itertools/0.14.0/itertools/trait.Itertools.html`，找到 `chunk_by`，读它的文档与示例。
4. 任选一个未在本章演示的 crate（例如 `uuid`），按第 18 节的清单评估它，写下三条理由，判断是否采用。

## 自测题

<details>
<summary>1. serde 本身能不能直接把结构体写成 JSON？</summary>

不能单独完成。serde 是框架，负责生成序列化代码。具体格式由 `serde_json` 等格式 crate 实现。
</details>

<details>
<summary>2. 库应该返回 anyhow::Error 还是 thiserror 定义的类型？</summary>

库应该返回具体的类型（通常由 thiserror 定义），让调用者能够匹配。anyhow 适合应用的顶层。
</details>

<details>
<summary>3. 为什么 regex 不支持回溯引用和环视？</summary>

regex 保证线性时间匹配，这两个特性需要回溯，会破坏这一保证。需要它们时用 fancy-regex，但要接受可能变慢的代价。
</details>

<details>
<summary>4. rand 0.9 里 thread_rng 和 gen_range 叫什么？</summary>

`thread_rng()` 改为 `rng()`，`gen_range` 改为 `random_range`（见 `e17_rand` 的注释）。
</details>

<details>
<summary>5. 为什么标准库有了 LazyLock 之后还要用 once_cell？</summary>

多数场景不再需要。`once_cell` 仍然提供可失败初始化等 API，并支持更早的 Rust 版本。是否需要要看具体 API 与你的最低版本要求。
</details>

<details>
<summary>6. tokio 里能不能在异步函数中持有 std::sync::Mutex 跨越 .await？</summary>

不建议。持锁跨 await 会阻塞运行时线程。需要跨 await 持锁时用 `tokio::sync::Mutex`。
</details>

<details>
<summary>7. iOS 的真机库和模拟器库能不能用 lipo 合并？</summary>

不能。真机与模拟器都是 arm64，但 SDK 不同。应当用 `xcodebuild -create-xcframework` 分别传入。
</details>

<details>
<summary>8. 为什么 cbindgen 不能直接传递 Rust 的 String？</summary>

`String` 的内存布局不是 C 兼容的。要跨边界，应当传 `*const c_char` 并约定释放函数，或改用 uniffi 处理。
</details>

## 关键词索引

- `anyhow`：见 4.1
- `aarch64-apple-ios`：见 16
- `bytes`：见 10
- `chrono`：见 7
- `cbindgen`：见 15.21、16
- `clap`：见 3
- `criterion`：见 15.23
- `cxx`：见 15.22
- `docs.rs`：见 19
- `futures`：见 13
- `itertools`：见 8
- `LazyLock`：见 9.2
- `OnceLock`：见 9.2
- `once_cell`：见 9.2
- `proptest`：见 14
- `rand`：见 9.1
- `rayon`：见 12
- `regex`：见 6
- `serde`：见 2
- `staticlib`：见 16
- `thiserror`：见 4.2
- `tokio`：见 11
- `tracing`：见 5
- `uniffi`：见 15.20、16
- `XCFramework`：见 16

## 扩展阅读

- [docs.rs](https://docs.rs)：所有已发布 crate 的文档。
- [crates.io](https://crates.io)：查看版本历史、下载量和依赖关系。
- [RustSec Advisory Database](https://rustsec.org/)：安全公告。
- [Awesome Rust](https://github.com/rust-unofficial/awesome-rust)：社区整理的 crate 分类目录。
- [The Rust Book 第 14 章](https://doc.rust-lang.org/book/ch14-00-more-about-cargo.html)：Cargo 与 crates.io 的基本概念。
- [uniffi 用户手册](https://mozilla.github.io/uniffi-rs/)：iOS 绑定生成的权威文档。
- [cbindgen 项目说明](https://github.com/mozilla/cbindgen)：C 头文件生成的配置选项。
- 本仓库的 `docs/x04-toolchain-and-workflow.md`：工具链、CI、XCFramework 打包流程。
