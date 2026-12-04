//! # c10_trait_assoc：关联类型、关联常量、supertrait、GAT、RPITIT、trait 里的 async fn
//!
//! 运行：`cargo run -p lab --bin c10_trait_assoc`
//!
//! 观察：关联类型 = “实现者决定的一个类型”；泛型参数 = “调用者可以选的类型”。
//!
//! ## 试着改改
//! 1. 给 `Counter` 再写一个 `impl Iterator for Counter`（Item 换一种）：E0119（冲突的实现），关联类型一个类型只能有一份。
//! 2. 把 `Convert<T>` 的两个 impl 删到只剩一个，再调用时不写目标类型，观察推断变简单。
//! 3. 删掉 `OutlinePrinter` 的 `Display` 约束的 impl（对没有 Display 的类型实现它）：E0277。
//! 4. 把 `Windows::get<'a>` 的 GAT 改成普通关联类型 `type Item = &[u8]`：E0106（缺生命周期）。

use std::fmt::{self, Display};
use std::future::Future;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

// ---------- 关联类型 ----------
struct Counter {
    n: u32,
}
impl Iterator for Counter {
    type Item = u32; // 每个类型只能有一个 Item
    fn next(&mut self) -> Option<u32> {
        if self.n < 5 {
            self.n += 1;
            Some(self.n)
        } else {
            None
        }
    }
}

// ---------- 泛型参数 trait：同一类型可以有多份实现 ----------
trait Convert<T> {
    fn convert(&self) -> T;
}
struct Celsius(f64);
impl Convert<f64> for Celsius {
    fn convert(&self) -> f64 {
        self.0 * 1.8 + 32.0
    }
}
impl Convert<String> for Celsius {
    fn convert(&self) -> String {
        format!("{:.1}°C", self.0)
    }
}

// ---------- 关联常量 ----------
trait Shape {
    const SIDES: u32;
    const NAME: &'static str = "未命名"; // 可以有默认值
    fn describe() -> String {
        format!("{} 有 {} 条边", Self::NAME, Self::SIDES)
    }
}
struct Triangle;
struct Hexagon;
impl Shape for Triangle {
    const SIDES: u32 = 3;
    const NAME: &'static str = "三角形";
}
impl Shape for Hexagon {
    const SIDES: u32 = 6;
}

// ---------- supertrait ----------
/// `OutlinePrinter: Display` 表示：要实现 OutlinePrinter，必须先实现 Display。
trait OutlinePrinter: Display {
    fn outline_print(&self) {
        let s = self.to_string(); // 能用 to_string 正因为有 Display 超 trait
        let w = s.chars().count();
        println!("  {}", "*".repeat(w + 4));
        println!("  * {s} *");
        println!("  {}", "*".repeat(w + 4));
    }
}
struct Point {
    x: i32,
    y: i32,
}
impl Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}
impl OutlinePrinter for Point {}

// ---------- GAT（泛型关联类型）：lending iterator ----------
trait LendingIter {
    type Item<'a>
    where
        Self: 'a;
    fn next<'a>(&'a mut self) -> Option<Self::Item<'a>>;
}
/// 每次借出一个“可变窗口”；窗口之间可以重叠，标准 Iterator 做不到。
struct Windows<'s> {
    data: &'s mut [u8],
    pos: usize,
    size: usize,
}
impl<'s> LendingIter for Windows<'s> {
    type Item<'a>
        = &'a mut [u8]
    where
        Self: 'a;
    // 这里写成省略形式 `&mut self -> Option<&mut [u8]>` 与 trait 里的签名等价（见 ch10-lifetimes 省略规则）
    fn next(&mut self) -> Option<&mut [u8]> {
        let w = self.data.get_mut(self.pos..self.pos + self.size)?;
        self.pos += 1;
        Some(w)
    }
}

// ---------- RPITIT：trait 方法里直接返回 impl Trait ----------
trait Container {
    fn items(&self) -> impl Iterator<Item = u32> + '_;
}
struct Evens(Vec<u32>);
impl Container for Evens {
    fn items(&self) -> impl Iterator<Item = u32> + '_ {
        self.0.iter().copied().filter(|x| x % 2 == 0)
    }
}

// ---------- trait 里的 async fn ----------
trait Fetcher {
    async fn fetch(&self, id: u32) -> String;
}
struct Fake;
impl Fetcher for Fake {
    async fn fetch(&self, id: u32) -> String {
        format!("记录#{id}")
    }
}
async fn use_fetcher<F: Fetcher>(f: &F) -> String {
    let a = f.fetch(1).await;
    let b = f.fetch(2).await;
    format!("{a} + {b}")
}

/// 极简执行器：只能跑“不会真正挂起”的 future（演示用）。生产中用 tokio，见 ch17。
fn block_on<F: Future>(fut: F) -> F::Output {
    let mut fut = pin!(fut);
    let mut cx = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(v) = fut.as_mut().poll(&mut cx) {
            return v;
        }
    }
}

fn main() {
    println!("[步骤1] 关联类型：Iterator::Item");
    let sum: u32 = Counter { n: 0 }
        .zip(Counter { n: 0 }.skip(1))
        .map(|(a, b)| a * b)
        .filter(|x| x % 3 == 0)
        .sum();
    println!("  sum = {sum}");
    let v: Vec<<Counter as Iterator>::Item> = Counter { n: 2 }.collect(); // 写出关联类型的完整路径
    println!("  collect = {v:?}");

    println!("[步骤2] 泛型 trait：同一类型多种 Convert，靠目标类型挑选");
    let c = Celsius(36.6);
    let f: f64 = c.convert();
    let s: String = c.convert();
    println!("  {f:.2}°F / {s}");

    println!("[步骤3] 关联常量");
    println!("  {}", Triangle::describe());
    println!("  {}", Hexagon::describe());
    println!(
        "  Triangle::SIDES + Hexagon::SIDES = {}",
        Triangle::SIDES + Hexagon::SIDES
    );

    println!("[步骤4] supertrait");
    Point { x: 1, y: -3 }.outline_print();

    println!("[步骤5] GAT：可重叠的可变窗口（LendingIterator）");
    let mut buf = [1u8, 2, 3, 4];
    let mut w = Windows {
        data: &mut buf,
        pos: 0,
        size: 2,
    };
    while let Some(win) = w.next() {
        win[1] += win[0]; // 修改窗口，后续窗口能看到
        println!("  窗口 -> {win:?}");
    }
    println!("  最终 buf = {buf:?}");

    println!("[步骤6] RPITIT");
    let e = Evens(vec![1, 2, 3, 4, 6]);
    println!("  偶数 = {:?}", e.items().collect::<Vec<_>>());

    println!("[步骤7] trait 里的 async fn（用极简 block_on 驱动）");
    println!("  {}", block_on(use_fetcher(&Fake)));
}
