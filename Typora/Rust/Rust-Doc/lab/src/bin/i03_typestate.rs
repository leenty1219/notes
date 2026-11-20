//! # i03_typestate：类型状态模式（typestate）
//!
//! 运行：`cargo run -p lab --bin i03_typestate`
//!
//! 核心想法：把"对象当前处于哪个状态"编码进类型参数里，
//! 非法的状态转换在编译期就被拒绝，运行时没有任何额外开销（状态标记是零大小类型）。
//!
//! 观察输出：
//! - 第 1 节：连接 `Closed → Open → Authenticated`，每一步消耗旧值、返回新状态的值；
//! - 第 2 节：builder typestate：必填项没填就调用不了 `build()`；
//! - 第 3 节：状态标记类型 `size_of` 为 0，`PhantomData` 也不占空间。
//!
//! ## 试着改改
//! 1. 取消 main 第 1 节里注释掉的 `conn.send("x");`（此时 `conn` 还是 `Connection<Closed>`）
//!    → 编译错误 E0599（no method named `send` found for struct `Connection<Closed>`，并提示 "the method was found for `Connection<Authenticated>`"）。
//! 2. 在第 1 节末尾加 `println!("{}", conn.addr());`（`conn` 已经在 `authenticate` 里被消耗）
//!    → 编译错误 E0382（borrow of moved value: `conn`）。
//! 3. 取消第 2 节注释掉的 `let bad = ConfigBuilder::new().port(8080).build();`
//!    → 编译错误 E0599（no method named `build` found for struct `ConfigBuilder<NoHost, HasPort>`）。
//! 4. 删掉 `Connection` 里的 `_state: PhantomData<S>` 字段（以及构造处的 `_state: PhantomData`）
//!    → 编译错误 E0392（type parameter `S` is never used）。

use std::marker::PhantomData;

// ============ 1. 连接状态机 ============
// 状态标记：空结构体，零大小。它们只在类型层面存在。
struct Closed;
struct Open;
struct Authenticated;

// S 只用来"标记"，struct 里没有字段用到它，
// 所以必须加 PhantomData<S> 告诉编译器"我在逻辑上用到了 S"，否则 E0392。
struct Connection<S> {
    addr: String,
    _state: PhantomData<S>,
}

// 所有状态共有的方法放在泛型 impl 里
impl<S> Connection<S> {
    fn addr(&self) -> &str {
        &self.addr
    }
}

// 只有 Closed 能 new / open
impl Connection<Closed> {
    fn new(addr: &str) -> Self {
        println!("  [new] 创建连接 {addr}（Closed）");
        Connection {
            addr: addr.to_string(),
            _state: PhantomData,
        }
    }

    // 注意 self 按值：旧的 Closed 连接被消耗，只能拿到新状态的连接
    fn open(self) -> Connection<Open> {
        println!("  [open] Closed → Open");
        Connection {
            addr: self.addr,
            _state: PhantomData,
        }
    }
}

impl Connection<Open> {
    fn authenticate(self, token: &str) -> Result<Connection<Authenticated>, Connection<Open>> {
        if token == "secret" {
            println!("  [auth] Open → Authenticated");
            Ok(Connection {
                addr: self.addr,
                _state: PhantomData,
            })
        } else {
            println!("  [auth] token 错误，仍然是 Open");
            // 失败时把原来的 Open 连接还给调用者，让他可以重试
            Err(self)
        }
    }
}

impl Connection<Authenticated> {
    fn send(&self, msg: &str) {
        println!("  [send] 通过 {} 发送：{msg}", self.addr);
    }
}

// ============ 2. builder typestate：必填项编译期检查 ============
struct NoHost;
struct HasHost(String);
struct NoPort;
struct HasPort(u16);

struct ConfigBuilder<H, P> {
    host: H,
    port: P,
    verbose: bool, // 可选项，不进类型参数
}

#[derive(Debug)]
struct Config {
    host: String,
    port: u16,
    verbose: bool,
}

impl ConfigBuilder<NoHost, NoPort> {
    fn new() -> Self {
        ConfigBuilder {
            host: NoHost,
            port: NoPort,
            verbose: false,
        }
    }
}

impl<H, P> ConfigBuilder<H, P> {
    // 可选项在任何状态都能设置
    fn verbose(mut self, v: bool) -> Self {
        self.verbose = v;
        self
    }

    // 设置 host：H 变成 HasHost，P 原样保留
    fn host(self, h: &str) -> ConfigBuilder<HasHost, P> {
        ConfigBuilder {
            host: HasHost(h.to_string()),
            port: self.port,
            verbose: self.verbose,
        }
    }

    fn port(self, p: u16) -> ConfigBuilder<H, HasPort> {
        ConfigBuilder {
            host: self.host,
            port: HasPort(p),
            verbose: self.verbose,
        }
    }
}

// build 只存在于"两个必填项都填了"的状态，并且不需要返回 Result
impl ConfigBuilder<HasHost, HasPort> {
    fn build(self) -> Config {
        Config {
            host: self.host.0,
            port: self.port.0,
            verbose: self.verbose,
        }
    }
}

fn main() {
    println!("== 1. 连接状态机 ==");
    let conn = Connection::new("10.0.0.1:443");
    // conn.send("x");  // 编译不过：Connection<Closed> 没有 send
    let conn = conn.open(); // 变量遮蔽（shadowing）：旧的 conn 已经被 move 走
    let conn = match conn.authenticate("wrong") {
        Ok(_) => unreachable!(),
        Err(still_open) => {
            println!("  拿回了 Open 连接 {}，换个 token 重试", still_open.addr());
            still_open
        }
    };
    match conn.authenticate("secret") {
        Ok(authed) => authed.send("hello"),
        Err(_) => unreachable!(),
    }

    println!("\n== 2. builder typestate ==");
    // 顺序无所谓：port 和 host 谁先谁后都行
    let cfg = ConfigBuilder::new()
        .port(8080)
        .verbose(true)
        .host("localhost")
        .build();
    println!(
        "{cfg:?}  → 读字段：{}:{} verbose={}",
        cfg.host, cfg.port, cfg.verbose
    );
    // 下面这行编译不过（缺 host）：
    // let bad = ConfigBuilder::new().port(8080).build();

    println!("\n== 3. 零成本 ==");
    println!(
        "size_of::<Closed>={} size_of::<PhantomData<Open>>={}",
        size_of::<Closed>(),
        size_of::<PhantomData<Open>>()
    );
    println!(
        "size_of::<Connection<Closed>>={} == size_of::<String>={}",
        size_of::<Connection<Closed>>(),
        size_of::<String>()
    );
    assert_eq!(size_of::<Connection<Authenticated>>(), size_of::<String>());
}
