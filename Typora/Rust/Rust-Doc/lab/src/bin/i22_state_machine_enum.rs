//! 用 enum 写状态机: 转换消费 `self`、非法转换把所有权还给调用者、typestate 版本，
//! 以及用泛型注入 `Clock` 让带时间的逻辑可以确定性地测试 (fake clock)。
//!
//! 运行: `cargo run -p lab --bin i22_state_machine_enum`
//! 测试: `cargo test -p lab --bin i22_state_machine_enum` (本文件末尾有 `#[cfg(test)]` 单元测试)
//!
//! 观察输出:
//! - `== 1 ==` enum 状态机: 每个状态携带**自己专属**的数据，非法转换得到 `Err` 且订单没丢。
//! - `== 2 ==` typestate: 非法转换在**编译期**就不存在这个方法。
//! - `== 3 ==` 依赖注入: `Session<C: Clock>`，用 `FakeClock` 手动拨动时间，输出完全确定。
//! - `== 4 ==` 自动取消未支付订单: 状态机 + 时钟的组合。
//!
//! 试着改改:
//! 1. 在 `Order::apply` 的 `match` 里删掉 `(Order::Shipped { .. }, Event::Deliver)` 那一支:
//!    不会有编译错误 (有兜底 `_` 分支)，但 Shipped 订单再也无法送达，这就是 `_ =>` 的代价:
//!    把兜底分支改成逐个列出非法组合，新增状态/事件时编译器才会提醒你 (E0004)。
//! 2. 在 `section_typestate` 里取消注释 `// let _ = draft.ship(..)` 那行 (对 `Order2<Draft>` 调 `ship`):
//!    E0599 `no method named `ship` found for struct `Order2<Draft>``。
//! 3. 把 `Session::is_expired` 里的 `>=` 改成 `>`: 运行单元测试 `cargo test -p lab --bin i22_state_machine_enum`，
//!    `expires_exactly_at_ttl` 失败 —— 边界条件用 fake clock 一测就现形。
//! 4. 把 `FakeClock` 里的 `Cell<u64>` 换成 `u64`，`advance(&self, ..)` 里写 `self.now += d`:
//!    E0594 cannot assign to `self.now`, which is behind a `&` reference。(`Cell` 让时钟可以被共享引用拨动)

use std::cell::Cell;
use std::fmt;
use std::marker::PhantomData;
use std::time::{SystemTime, UNIX_EPOCH};

// ---------------------------------------------------------------------------
// Clock: 测试缝 (testing seam)
// ---------------------------------------------------------------------------

/// 业务代码依赖这个 trait，而不是直接调用 `SystemTime::now()`。
trait Clock {
    /// 当前时间，单位: 秒 (自 Unix 纪元)。
    fn now(&self) -> u64;
}

struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0)
    }
}

/// 假时钟: 时间由测试手动拨动。内部用 Cell，所以拨动只需要 `&self`，
/// 可以一边被 `Session` 借用一边被测试代码拨动。
struct FakeClock {
    now: Cell<u64>,
}

impl FakeClock {
    fn new(start: u64) -> Self {
        FakeClock {
            now: Cell::new(start),
        }
    }
    fn advance(&self, secs: u64) {
        self.now.set(self.now.get() + secs);
    }
}

impl Clock for FakeClock {
    fn now(&self) -> u64 {
        self.now.get()
    }
}

// 让 &C 也是 Clock: 调用者可以保留 FakeClock 的所有权，同时把引用交给 Session。
impl<C: Clock + ?Sized> Clock for &C {
    fn now(&self) -> u64 {
        (**self).now()
    }
}

// ---------------------------------------------------------------------------
// 1. enum 状态机
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
enum Order {
    Draft {
        items: Vec<String>,
    },
    Paid {
        items: Vec<String>,
        paid_at: u64,
    },
    Shipped {
        items: Vec<String>,
        tracking: String,
    },
    Delivered {
        tracking: String,
    },
    Cancelled {
        reason: String,
    },
}

#[derive(Debug, Clone, PartialEq)]
enum Event {
    AddItem(String),
    Pay,
    Ship(String),
    Deliver,
    Cancel(String),
}

/// 非法转换: 把订单原样还给调用者 (所有权没丢)，附带出错的事件。
#[derive(Debug, PartialEq)]
struct Invalid {
    order: Order,
    event: Event,
}

impl fmt::Display for Invalid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "cannot apply {:?} to {}", self.event, self.order.name())
    }
}

impl std::error::Error for Invalid {}

impl Order {
    fn name(&self) -> &'static str {
        match self {
            Order::Draft { .. } => "Draft",
            Order::Paid { .. } => "Paid",
            Order::Shipped { .. } => "Shipped",
            Order::Delivered { .. } => "Delivered",
            Order::Cancelled { .. } => "Cancelled",
        }
    }

    /// 转换函数: 消费 self，返回新状态。旧状态不可能被继续使用 (move 语义)。
    fn apply(self, event: Event, clock: &impl Clock) -> Result<Order, Invalid> {
        Ok(match (self, event) {
            (Order::Draft { mut items }, Event::AddItem(item)) => {
                items.push(item);
                Order::Draft { items }
            }
            (Order::Draft { items }, Event::Pay) if !items.is_empty() => Order::Paid {
                items,
                paid_at: clock.now(),
            },
            (Order::Paid { items, .. }, Event::Ship(tracking)) => {
                Order::Shipped { items, tracking }
            }
            (Order::Shipped { tracking, .. }, Event::Deliver) => Order::Delivered { tracking },
            // 已发货前都可以取消
            (Order::Draft { .. } | Order::Paid { .. }, Event::Cancel(reason)) => {
                Order::Cancelled { reason }
            }
            // 其余组合一律非法: 把 order 和 event 原样塞回错误里
            (order, event) => return Err(Invalid { order, event }),
        })
    }
}

fn section_enum_machine() {
    println!("== 1. enum 状态机 ==");
    let clock = FakeClock::new(1_000);
    let mut order = Order::Draft { items: vec![] };

    // 空订单不能付款: Err 里把订单还给我们
    match order.apply(Event::Pay, &clock) {
        Ok(_) => unreachable!(),
        Err(e) => {
            println!("  错误: {e}");
            order = e.order; // 拿回所有权，继续使用
        }
    }

    for ev in [
        Event::AddItem("book".into()),
        Event::AddItem("pen".into()),
        Event::Pay,
        Event::Ship("TRK-42".into()),
        Event::Deliver,
    ] {
        let label = format!("{ev:?}");
        order = match order.apply(ev, &clock) {
            Ok(next) => {
                println!("  {label:<22} => {}", next.name());
                next
            }
            Err(e) => {
                println!("  {label:<22} => 失败: {e}");
                e.order
            }
        };
        clock.advance(10);
    }
    println!("  终态 = {order:?}");
    // 终态后任何事件都非法
    let r = order.apply(Event::Cancel("late".into()), &clock);
    println!("  对 Delivered 再 Cancel => {}", r.unwrap_err());
}

// ---------------------------------------------------------------------------
// 2. typestate: 非法转换在编译期不存在
// ---------------------------------------------------------------------------

struct Draft;
struct Paid;
struct Shipped;

struct Order2<S> {
    items: Vec<String>,
    _state: PhantomData<S>,
}

impl Order2<Draft> {
    fn new() -> Self {
        Order2 {
            items: vec![],
            _state: PhantomData,
        }
    }
    fn add(mut self, item: &str) -> Self {
        self.items.push(item.to_string());
        self
    }
    fn pay(self) -> Result<Order2<Paid>, Self> {
        if self.items.is_empty() {
            Err(self)
        } else {
            Ok(Order2 {
                items: self.items,
                _state: PhantomData,
            })
        }
    }
}

impl Order2<Paid> {
    fn ship(self) -> Order2<Shipped> {
        Order2 {
            items: self.items,
            _state: PhantomData,
        }
    }
}

impl Order2<Shipped> {
    fn items(&self) -> &[String] {
        &self.items
    }
}

fn section_typestate() {
    println!("\n== 2. typestate: 状态编码进类型 ==");
    let draft = Order2::new();
    // let _ = draft.ship();  // E0599: Order2<Draft> 没有 ship
    let draft = match draft.pay() {
        Ok(_) => unreachable!(),
        Err(d) => {
            println!(
                "  空订单 pay 失败，订单原样返回 (items = {})",
                d.items.len()
            );
            d
        }
    };
    let shipped = draft.add("lamp").pay().map(Order2::ship);
    match shipped {
        Ok(s) => println!("  正常流程 => Shipped, items = {:?}", s.items()),
        Err(_) => unreachable!(),
    }
    println!("  取舍: typestate 零运行时开销、非法转换编译不过; 但状态在**编译期**已知才好用，");
    println!("        要放进同一个 Vec 或从数据库读出状态时，仍然需要 enum (运行时状态)");
}

// ---------------------------------------------------------------------------
// 3. DI: Session<C: Clock>
// ---------------------------------------------------------------------------

struct Session<C: Clock> {
    clock: C,
    ttl_secs: u64,
    last_seen: u64,
}

impl<C: Clock> Session<C> {
    fn new(clock: C, ttl_secs: u64) -> Self {
        let last_seen = clock.now();
        Session {
            clock,
            ttl_secs,
            last_seen,
        }
    }
    fn touch(&mut self) {
        self.last_seen = self.clock.now();
    }
    fn is_expired(&self) -> bool {
        self.clock.now() - self.last_seen >= self.ttl_secs
    }
}

fn section_di() {
    println!("\n== 3. DI: 用 FakeClock 测试时间相关逻辑 ==");
    let clock = FakeClock::new(100);
    let mut s = Session::new(&clock, 30);
    println!("  t={} 刚创建: expired={}", clock.now(), s.is_expired());
    clock.advance(29);
    println!("  t={} : expired={}", clock.now(), s.is_expired());
    clock.advance(1);
    println!(
        "  t={} : expired={} (恰好到 ttl)",
        clock.now(),
        s.is_expired()
    );
    s.touch();
    println!("  t={} touch 之后: expired={}", clock.now(), s.is_expired());

    // 生产环境用 SystemClock: 具体时间值每次不同，所以只断言"合理"
    let real = Session::new(SystemClock, 3600);
    println!(
        "  SystemClock 版本也能用: expired={} (时间戳 > 2020 年: {})",
        real.is_expired(),
        real.last_seen > 1_577_836_800
    );
}

// ---------------------------------------------------------------------------
// 4. 状态机 + 时钟
// ---------------------------------------------------------------------------

/// 超时未支付的草稿自动取消。时钟通过参数注入，状态机本身仍然是纯函数。
fn expire_unpaid(order: Order, created_at: u64, clock: &impl Clock, ttl: u64) -> Order {
    match order {
        Order::Draft { .. } if clock.now() - created_at >= ttl => Order::Draft { items: vec![] }
            .apply(Event::Cancel("unpaid timeout".into()), clock)
            .expect("Draft 可以取消"),
        other => other,
    }
}

fn section_timeout() {
    println!("\n== 4. 超时自动取消 ==");
    let clock = FakeClock::new(0);
    let created = clock.now();
    let order = Order::Draft {
        items: vec!["x".into()],
    };
    let order = expire_unpaid(order, created, &clock, 60);
    println!("  t=0   => {}", order.name());
    clock.advance(61);
    let order = expire_unpaid(order, created, &clock, 60);
    println!("  t=61  => {} {:?}", order.name(), order);
}

fn main() {
    section_enum_machine();
    section_typestate();
    section_di();
    section_timeout();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expires_exactly_at_ttl() {
        let clock = FakeClock::new(0);
        let s = Session::new(&clock, 10);
        clock.advance(9);
        assert!(!s.is_expired());
        clock.advance(1);
        assert!(s.is_expired());
    }

    #[test]
    fn empty_order_cannot_be_paid_and_is_returned() {
        let clock = FakeClock::new(0);
        let err = Order::Draft { items: vec![] }
            .apply(Event::Pay, &clock)
            .unwrap_err();
        assert_eq!(err.order, Order::Draft { items: vec![] });
    }

    #[test]
    fn happy_path_reaches_delivered() {
        let clock = FakeClock::new(5);
        let mut o = Order::Draft { items: vec![] };
        for ev in [
            Event::AddItem("a".into()),
            Event::Pay,
            Event::Ship("T".into()),
            Event::Deliver,
        ] {
            o = o.apply(ev, &clock).unwrap();
        }
        assert_eq!(
            o,
            Order::Delivered {
                tracking: "T".into()
            }
        );
    }
}
