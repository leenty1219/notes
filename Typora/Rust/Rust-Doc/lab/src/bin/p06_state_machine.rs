//! # p06_state_machine：用枚举写状态机——订单生命周期 + 红绿灯
//!
//! 运行：`cargo run -p lab --bin p06_state_machine`
//! 测试：`cargo test -p lab --bin p06_state_machine`
//!
//! 综合运用：数据携带的枚举变体、`match`（守卫 / 多选 / 嵌套）、`Option`、`if let`、`let else`、
//! `matches!`、`impl` 块、`Display`、`mem::take`、`Result` 错误携带「被拒绝的旧状态」。
//!
//! ## 核心设计
//! - 状态 = 枚举，**每个状态携带它独有的数据**（Shipped 才有运单号，Cancelled 才有退款）。
//!   这样「未发货的订单有运单号」这种非法状态根本无法表示（make illegal states unrepresentable）。
//! - 转换 = `fn apply(self, event) -> Result<State, Rejected>`：按值消耗旧状态，返回新状态；
//!   非法转换时把旧状态原样放进错误里还回来，数据不会丢。
//! - `Order::handle(&mut self, ..)` 用 `mem::take` 把状态「借出来」再放回去，绕开 `&mut` 后面不能 move 的限制。
//!
//! ## 观察什么
//! - 第一幕：一条正常的订单生命周期。
//! - 第二幕：各种非法转换被拒绝，状态保持不变。
//! - 第三幕：取消订单（已付款会退款，已发货则不能取消）。
//! - 第四幕：红绿灯——最小的状态机，`next(self)` 一行 match。
//!
//! ## 试着改改
//! 1. 在 `OrderState` 里新增变体 `Refunded`，不改 `apply` 和 `Display` → E0004（non-exhaustive patterns）。照着编译器提示补全。
//! 2. 把 `apply` 的 `match (self, event)` 里的某个具体分支删掉，让它掉进 `(state, event) => Err(..)` 兜底，观察行为。
//! 3. 给 `Deliver` 事件增加「必须在 Shipped 之后」之外的限制：例如收货人为空时拒绝。
//! 4. 在 `Event` 里新增 `Return`（退货）事件，只允许在 Delivered 状态使用，补全 Display 和 apply。
//! 5. 把 `Order::handle` 里的 `mem::take` 换成直接 `self.state.apply(event)` → E0507（cannot move out of `self.state` behind a mutable reference）。

use std::fmt;
use std::mem;

// ─────────────────────────── 领域类型 ───────────────────────────

/// 金额一律用「分」，避免浮点误差。
type Cents = u64;

#[derive(Debug, Clone, PartialEq)]
struct Item {
    name: String,
    price: Cents,
    qty: u32,
}

impl Item {
    fn new(name: &str, price: Cents, qty: u32) -> Self {
        Item {
            name: name.to_string(),
            price,
            qty,
        }
    }

    fn subtotal(&self) -> Cents {
        self.price * self.qty as u64
    }
}

fn yuan(c: Cents) -> String {
    format!("¥{}.{:02}", c / 100, c % 100)
}

/// 取消原因：枚举也可以嵌套枚举。
#[derive(Debug, Clone, PartialEq)]
enum CancelReason {
    CustomerRequest,
    OutOfStock { sku: String },
    PaymentTimeout,
}

impl fmt::Display for CancelReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CancelReason::CustomerRequest => write!(f, "客户主动取消"),
            CancelReason::OutOfStock { sku } => write!(f, "缺货（{sku}）"),
            CancelReason::PaymentTimeout => write!(f, "支付超时"),
        }
    }
}

/// 订单状态：每个变体携带该状态独有的数据。
/// 实现 Default 是为了 `mem::take`：它需要给原位置留一个「占位值」。
#[derive(Debug, Clone, PartialEq, Default)]
enum OrderState {
    /// 草稿：还在加购物车
    #[default]
    Draft,
    /// 草稿之后有了商品，等待支付
    Pending { items: Vec<Item> },
    Paid {
        items: Vec<Item>,
        payment_id: u64,
        paid: Cents,
    },
    Shipped {
        items: Vec<Item>,
        payment_id: u64,
        paid: Cents,
        tracking: String,
    },
    Delivered {
        items: Vec<Item>,
        tracking: String,
        signed_by: Option<String>,
    },
    Cancelled {
        reason: CancelReason,
        refund: Option<Cents>,
    },
}

/// 事件：驱动状态转换的外部输入。
#[derive(Debug, Clone, PartialEq)]
enum Event {
    AddItem(Item),
    Pay { payment_id: u64, amount: Cents },
    Ship { tracking: String },
    Deliver { signed_by: Option<String> },
    Cancel(CancelReason),
}

/// 被拒绝的转换：把旧状态原样带回去，调用者不会因为失败而丢数据。
#[derive(Debug)]
struct Rejected {
    state: OrderState,
    reason: String,
}

// ─────────────────────────── Display ───────────────────────────

impl fmt::Display for OrderState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            OrderState::Draft => write!(f, "草稿"),
            OrderState::Pending { items } => write!(
                f,
                "待支付（{} 种商品，合计 {}）",
                items.len(),
                yuan(total(items))
            ),
            OrderState::Paid {
                paid, payment_id, ..
            } => write!(f, "已支付 {}（支付单 #{payment_id}）", yuan(*paid)),
            OrderState::Shipped { tracking, .. } => write!(f, "已发货（运单 {tracking}）"),
            OrderState::Delivered {
                signed_by: Some(who),
                ..
            } => write!(f, "已送达（{who} 签收）"),
            OrderState::Delivered {
                signed_by: None, ..
            } => write!(f, "已送达（无人签收，放在门口）"),
            OrderState::Cancelled {
                reason,
                refund: Some(r),
            } => write!(f, "已取消：{reason}，退款 {}", yuan(*r)),
            OrderState::Cancelled {
                reason,
                refund: None,
            } => write!(f, "已取消：{reason}（无需退款）"),
        }
    }
}

impl fmt::Display for Event {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Event::AddItem(i) => write!(f, "加购 {}×{}", i.name, i.qty),
            Event::Pay { amount, .. } => write!(f, "支付 {}", yuan(*amount)),
            Event::Ship { tracking } => write!(f, "发货 {tracking}"),
            Event::Deliver { .. } => write!(f, "送达"),
            Event::Cancel(r) => write!(f, "取消（{r}）"),
        }
    }
}

// ─────────────────────────── 核心：转换函数 ───────────────────────────

fn total(items: &[Item]) -> Cents {
    items.iter().map(Item::subtotal).sum()
}

impl OrderState {
    /// 状态名（给日志/统计用）。
    fn name(&self) -> &'static str {
        match self {
            OrderState::Draft => "Draft",
            OrderState::Pending { .. } => "Pending",
            OrderState::Paid { .. } => "Paid",
            OrderState::Shipped { .. } => "Shipped",
            OrderState::Delivered { .. } => "Delivered",
            OrderState::Cancelled { .. } => "Cancelled",
        }
    }

    /// 终态：不会再变化。matches! 对「是否属于这几个变体」特别顺手。
    fn is_terminal(&self) -> bool {
        matches!(
            self,
            OrderState::Delivered { .. } | OrderState::Cancelled { .. }
        )
    }

    /// 付款后的商品列表（Option：不是所有状态都有商品清单）。
    fn items(&self) -> Option<&[Item]> {
        match self {
            OrderState::Pending { items }
            | OrderState::Paid { items, .. }
            | OrderState::Shipped { items, .. }
            | OrderState::Delivered { items, .. } => Some(items),
            OrderState::Draft | OrderState::Cancelled { .. } => None,
        }
    }

    /// 状态转换：消耗 self，返回新状态。
    fn apply(self, event: Event) -> Result<OrderState, Rejected> {
        // 同时 match「旧状态」和「事件」：元组 match 是写状态机的标准姿势。
        match (self, event) {
            // 草稿 + 加购 → 待支付
            (OrderState::Draft, Event::AddItem(item)) => {
                Ok(OrderState::Pending { items: vec![item] })
            }
            // 待支付 + 加购 → 继续加购（同名商品合并数量）
            (OrderState::Pending { mut items }, Event::AddItem(item)) => {
                match items.iter_mut().find(|i| i.name == item.name) {
                    Some(existing) => existing.qty += item.qty,
                    None => items.push(item),
                }
                Ok(OrderState::Pending { items })
            }
            // 待支付 + 支付：金额必须与商品合计相等（守卫 if）
            (OrderState::Pending { items }, Event::Pay { payment_id, amount })
                if amount == total(&items) =>
            {
                Ok(OrderState::Paid {
                    items,
                    payment_id,
                    paid: amount,
                })
            }
            (state @ OrderState::Pending { .. }, Event::Pay { amount, .. }) => {
                // `state @ 模式`：同时匹配结构并把整个值绑定到 state，方便原样放回错误里
                let due = state.items().map(total).unwrap_or(0);
                Err(Rejected {
                    reason: format!("支付金额 {} 与应付 {} 不符", yuan(amount), yuan(due)),
                    state,
                })
            }
            // 已支付 + 发货
            (
                OrderState::Paid {
                    items,
                    payment_id,
                    paid,
                },
                Event::Ship { tracking },
            ) => Ok(OrderState::Shipped {
                items,
                payment_id,
                paid,
                tracking,
            }),
            // 已发货 + 送达
            (
                OrderState::Shipped {
                    items, tracking, ..
                },
                Event::Deliver { signed_by },
            ) => Ok(OrderState::Delivered {
                items,
                tracking,
                signed_by,
            }),

            // ── 取消：规则取决于当前状态 ──
            (OrderState::Draft | OrderState::Pending { .. }, Event::Cancel(reason)) => {
                Ok(OrderState::Cancelled {
                    reason,
                    refund: None,
                })
            } // 没付钱，无需退款
            (OrderState::Paid { paid, .. }, Event::Cancel(reason)) => Ok(OrderState::Cancelled {
                reason,
                refund: Some(paid),
            }), // 已付款，全额退款
            (state @ OrderState::Shipped { .. }, Event::Cancel(_)) => Err(Rejected {
                state,
                reason: "已发货，不能取消（请走退货流程）".to_string(),
            }),

            // ── 兜底：其它所有组合都是非法转换 ──
            // 兜底分支让「新增变体/事件」时仍会编译通过；若想让编译器逼你逐个审视，可以去掉它、列全组合。
            (state, event) => {
                let reason = format!("在「{}」状态下不能处理事件「{event}」", state.name());
                Err(Rejected { state, reason })
            }
        }
    }
}

// ─────────────────────────── 订单：状态 + 历史 ───────────────────────────

struct Order {
    id: u32,
    state: OrderState,
    history: Vec<String>,
}

impl Order {
    fn new(id: u32) -> Self {
        Order {
            id,
            state: OrderState::default(),
            history: Vec::new(),
        }
    }

    /// 处理事件。`&mut self` 后面不能直接把 self.state move 出去，
    /// 所以先 `mem::take` 取走（原处留下 Default = Draft），转换完再放回。
    fn handle(&mut self, event: Event) -> Result<(), String> {
        let desc = event.to_string();
        let old = mem::take(&mut self.state);
        let from = old.name();
        match old.apply(event) {
            Ok(new_state) => {
                self.history
                    .push(format!("{from} --[{desc}]--> {}", new_state.name()));
                self.state = new_state;
                Ok(())
            }
            Err(Rejected { state, reason }) => {
                self.state = state; // 失败：把旧状态放回去，订单毫发无损
                self.history.push(format!("{from} --[{desc}]--> ✗ 被拒绝"));
                Err(reason)
            }
        }
    }

    fn report(&self) {
        println!("  订单 #{}：{}", self.id, self.state);
        // if let + Option：只在有商品清单时才打印明细
        if let Some(items) = self.state.items() {
            for it in items {
                println!("      - {} ×{} = {}", it.name, it.qty, yuan(it.subtotal()));
            }
        }
    }
}

// ─────────────────────────── 红绿灯：最小状态机 ───────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Light {
    Red,
    Green,
    Yellow,
    /// 数据携带：闪烁的黄灯还剩多少次
    FlashingYellow(u8),
}

impl Light {
    /// 转换函数：一个 match 就是整张状态转换表。
    fn next(self) -> Light {
        match self {
            Light::Red => Light::Green,
            Light::Green => Light::Yellow,
            Light::Yellow => Light::Red,
            Light::FlashingYellow(0) => Light::Red, // 闪完了回到红灯
            Light::FlashingYellow(n) => Light::FlashingYellow(n - 1),
        }
    }

    /// const fn：编译期就能算。每个状态持续多少秒。
    const fn seconds(self) -> u32 {
        match self {
            Light::Red => 30,
            Light::Green => 25,
            Light::Yellow => 3,
            Light::FlashingYellow(_) => 1,
        }
    }
}

// ─────────────────────────── main ───────────────────────────

fn act(title: &str) {
    println!("\n══════ {title} ══════");
}

fn try_event(order: &mut Order, event: Event) {
    let desc = event.to_string();
    match order.handle(event) {
        Ok(()) => println!("  ✓ {desc:<20} → {}", order.state),
        Err(why) => println!("  ✗ {desc:<20} → 被拒绝：{why}"),
    }
}

fn main() {
    println!("=== 状态机：订单与红绿灯 ===");

    act("第一幕：正常生命周期");
    let mut o1 = Order::new(1001);
    try_event(&mut o1, Event::AddItem(Item::new("机械键盘", 39900, 1)));
    try_event(&mut o1, Event::AddItem(Item::new("键帽", 4950, 2)));
    try_event(&mut o1, Event::AddItem(Item::new("键帽", 4950, 1))); // 同名合并
    o1.report();
    let due = o1.state.items().map(total).unwrap_or(0);
    try_event(
        &mut o1,
        Event::Pay {
            payment_id: 9001,
            amount: due,
        },
    );
    try_event(
        &mut o1,
        Event::Ship {
            tracking: "SF123456".into(),
        },
    );
    try_event(
        &mut o1,
        Event::Deliver {
            signed_by: Some("前台小王".into()),
        },
    );
    o1.report();
    println!("  是终态吗？{}", o1.state.is_terminal());
    println!("  历史：");
    for h in &o1.history {
        println!("    {h}");
    }

    act("第二幕：非法转换被拒绝，状态保持不变");
    let mut o2 = Order::new(1002);
    try_event(
        &mut o2,
        Event::Ship {
            tracking: "X".into(),
        },
    ); // Draft 不能发货
    try_event(&mut o2, Event::AddItem(Item::new("鼠标", 12900, 1)));
    try_event(
        &mut o2,
        Event::Pay {
            payment_id: 1,
            amount: 100,
        },
    ); // 金额不对
    println!("  金额不对之后订单仍是：{}", o2.state);
    try_event(
        &mut o2,
        Event::Pay {
            payment_id: 2,
            amount: 12900,
        },
    );
    try_event(
        &mut o2,
        Event::Pay {
            payment_id: 3,
            amount: 12900,
        },
    ); // 重复支付
    try_event(&mut o2, Event::Deliver { signed_by: None }); // 没发货就送达
    o2.report();

    act("第三幕：取消订单");
    let mut o3 = Order::new(1003);
    try_event(&mut o3, Event::Cancel(CancelReason::CustomerRequest)); // 草稿取消
    try_event(&mut o3, Event::AddItem(Item::new("x", 1, 1))); // 终态后继续操作
    let mut o4 = Order::new(1004);
    try_event(&mut o4, Event::AddItem(Item::new("耳机", 25000, 1)));
    try_event(
        &mut o4,
        Event::Pay {
            payment_id: 77,
            amount: 25000,
        },
    );
    try_event(
        &mut o4,
        Event::Cancel(CancelReason::OutOfStock {
            sku: "EAR-01".into(),
        }),
    ); // 已付款 → 退款
    let mut o5 = Order::new(1005);
    try_event(&mut o5, Event::AddItem(Item::new("显示器", 150000, 1)));
    try_event(
        &mut o5,
        Event::Pay {
            payment_id: 88,
            amount: 150000,
        },
    );
    try_event(
        &mut o5,
        Event::Ship {
            tracking: "JD888".into(),
        },
    );
    try_event(&mut o5, Event::Cancel(CancelReason::PaymentTimeout)); // 已发货 → 拒绝
    println!("  汇总：");
    for o in [&o1, &o2, &o3, &o4, &o5] {
        // let else：不是 Cancelled 的跳过；快乐路径不缩进
        let OrderState::Cancelled { reason, refund } = &o.state else {
            println!("    #{} 未取消（{}）", o.id, o.state.name());
            continue;
        };
        println!(
            "    #{} 已取消：{reason}，退款 {:?}",
            o.id,
            refund.map(yuan)
        );
    }

    act("第四幕：红绿灯");
    let mut light = Light::Red;
    let mut elapsed = 0;
    for _ in 0..6 {
        print!("  {light:?}({}s)", light.seconds());
        elapsed += light.seconds();
        light = light.next();
    }
    println!("\n  共 {elapsed} 秒，当前 {light:?}");
    let mut flash = Light::FlashingYellow(2);
    print!("  闪烁序列：");
    while flash != Light::Red {
        print!("{flash:?} → ");
        flash = flash.next();
    }
    println!("{flash:?}");
    const RED_SECONDS: u32 = Light::Red.seconds(); // const fn：编译期求值
    println!("  编译期常量 RED_SECONDS = {RED_SECONDS}");

    println!("\n=== 结束 ===");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pending() -> OrderState {
        OrderState::Draft
            .apply(Event::AddItem(Item::new("a", 100, 2)))
            .unwrap()
    }

    #[test]
    fn happy_path() {
        let s = pending();
        let s = s
            .apply(Event::Pay {
                payment_id: 1,
                amount: 200,
            })
            .unwrap();
        let s = s
            .apply(Event::Ship {
                tracking: "T".into(),
            })
            .unwrap();
        let s = s.apply(Event::Deliver { signed_by: None }).unwrap();
        assert!(s.is_terminal());
    }

    #[test]
    fn wrong_amount_returns_old_state() {
        let err = pending()
            .apply(Event::Pay {
                payment_id: 1,
                amount: 1,
            })
            .unwrap_err();
        assert_eq!(err.state, pending());
    }

    #[test]
    fn cancel_after_payment_refunds() {
        let s = pending()
            .apply(Event::Pay {
                payment_id: 1,
                amount: 200,
            })
            .unwrap();
        let s = s
            .apply(Event::Cancel(CancelReason::CustomerRequest))
            .unwrap();
        assert_eq!(
            s,
            OrderState::Cancelled {
                reason: CancelReason::CustomerRequest,
                refund: Some(200)
            }
        );
    }

    #[test]
    fn shipped_cannot_cancel() {
        let s = pending()
            .apply(Event::Pay {
                payment_id: 1,
                amount: 200,
            })
            .unwrap()
            .apply(Event::Ship {
                tracking: "T".into(),
            })
            .unwrap();
        assert!(
            s.apply(Event::Cancel(CancelReason::PaymentTimeout))
                .is_err()
        );
    }

    #[test]
    fn light_cycle() {
        assert_eq!(Light::Red.next().next().next(), Light::Red);
        assert_eq!(Light::FlashingYellow(0).next(), Light::Red);
    }
}
