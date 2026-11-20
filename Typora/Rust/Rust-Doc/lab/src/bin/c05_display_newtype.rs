//! # c05_display_newtype：手写 Display、newtype 模式、From/Into 转换
//!
//! 运行：`cargo run -p lab --bin c05_display_newtype`
//!
//! ## 观察什么
//! - 手写 `impl fmt::Display`：只要实现了它就白送 `.to_string()`，也能用 `{}`。
//! - `f.pad(...)` 让你的类型也支持 `{:>10}`、`{:-<10}` 这类宽度/对齐格式。
//! - newtype：`struct Meters(f64)` 与 `struct Feet(f64)` 是两种不同的类型，编译器帮你防止单位混用，而运行时零开销。
//! - 孤儿规则（orphan rule）：不能给外部类型实现外部 trait；用 newtype 包一层就可以。
//!
//! ## 试着改改
//! 1. 把 `Meters + Feet` 直接相加：`Meters(1.0) + Feet(1.0)` → E0369（cannot add）。
//! 2. 删掉 `impl fmt::Display for Point` 再 `println!("{p}")` → E0277（`Point` doesn't implement `std::fmt::Display`）。
//! 3. 在 `main` 里直接写 `impl fmt::Display for Vec<String> {...}` → E0117（孤儿规则：only traits defined in the current crate can be implemented for types defined outside of the crate）。
//! 4. 把 `UserId(u32)` 传给需要 `OrderId` 的函数 → E0308（mismatched types）。

use std::fmt;
use std::ops::Deref;

fn step(n: u32, title: &str) {
    println!("\n── 步骤 {n}：{title} ──");
}

// ── 1. 手写 Display ──────────────────────────
struct Point {
    x: i32,
    y: i32,
}

impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y) // write! 往 Formatter 里写，返回 fmt::Result
    }
}

// Debug 与 Display 的分工：Debug 给程序员（调试），Display 给最终用户。
impl fmt::Debug for Point {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Point")
            .field("x", &self.x)
            .field("y", &self.y)
            .finish()
    }
}

/// 想让 `{:>10}` 这类宽度格式生效，用 f.pad 而不是 write!
struct Name(&'static str);
impl fmt::Display for Name {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(self.0)
    }
}

// ── 2. newtype：单位安全 ─────────────────────
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
struct Meters(f64);
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
struct Feet(f64);

impl From<Feet> for Meters {
    fn from(f: Feet) -> Meters {
        Meters(f.0 * 0.3048)
    }
}

impl std::ops::Add for Meters {
    type Output = Meters;
    fn add(self, rhs: Meters) -> Meters {
        Meters(self.0 + rhs.0)
    }
}

impl fmt::Display for Meters {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:.2} m", self.0)
    }
}

/// 只接受米：传英尺会编译失败，不会再发生火星气候探测器那种单位事故。
fn describe_height(h: Meters) -> String {
    format!("身高 {h}")
}

// ── 3. newtype：区分同形状的 ID ───────────────
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct UserId(u32);
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct OrderId(u32);

fn find_order(user: UserId, order: OrderId) -> String {
    format!("用户 {} 的订单 {}", user.0, order.0)
}

// ── 4. newtype 绕过孤儿规则 ──────────────────
/// 不能直接 `impl Display for Vec<String>`（两个都是外部的），包一层就行。
struct Names(Vec<String>);

impl fmt::Display for Names {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{}]", self.0.join("、"))
    }
}

/// 实现 Deref，让 newtype 能直接调用内部类型的方法（慎用：见文档讨论）。
impl Deref for Names {
    type Target = Vec<String>;
    fn deref(&self) -> &Vec<String> {
        &self.0
    }
}

fn main() {
    println!("=== Display 与 newtype ===");

    step(1, "手写 Display：{} 与 to_string()");
    let p = Point { x: 3, y: -4 };
    println!("  Display：{p}");
    println!("  Debug  ：{p:?}");
    println!("  Debug 美化：{p:#?}");
    let s: String = p.to_string(); // 实现了 Display 就自动获得 ToString
    println!("  to_string() 得到 String：{s:?}，长度 {}", s.len());

    step(2, "f.pad：让宽度/对齐/填充生效");
    println!(
        "  [{:>8}] [{:<8}] [{:^8}] [{:*^8}]",
        Name("abc"),
        Name("abc"),
        Name("abc"),
        Name("abc")
    );
    println!(
        "  对比用 write! 的 Point：[{:>12}]（宽度被忽略，因为 write! 不理会它）",
        p
    );

    step(3, "newtype：编译期的单位安全");
    let h = Meters(1.8);
    let foot = Feet(6.0);
    println!("  {}", describe_height(h));
    // describe_height(foot); // ← E0308：expected `Meters`, found `Feet`
    println!("  必须显式转换：{}", describe_height(Meters::from(foot)));
    let m: Meters = foot.into(); // 实现了 From 就白送 Into
    println!("  into() 转换：{m}；相加：{}", h + m);
    println!(
        "  newtype 是零成本抽象：size_of::<Meters>() = {} = size_of::<f64>() = {}",
        size_of::<Meters>(),
        size_of::<f64>()
    );

    step(4, "newtype 区分同形状的 ID");
    let u = UserId(7);
    let o = OrderId(7);
    println!("  {}", find_order(u, o));
    // find_order(o, u); // ← E0308：参数顺序写反了编译器会告诉你
    println!("  数值都是 7，但 UserId 与 OrderId 是两个类型，不会弄混");

    step(5, "newtype 绕过孤儿规则 + Deref 借用内部方法");
    let names = Names(vec!["张三".into(), "李四".into()]);
    println!("  Display：{names}");
    println!(
        "  Deref 之后可以直接调 Vec 的方法：len = {}，first = {:?}",
        names.len(),
        names.first()
    );
    println!(
        "  ⚠ 对「只想复用几个方法」的场景，社区更推荐手写转发方法或 derive_more 等 crate，滥用 Deref 会让 API 边界变模糊。"
    );

    println!("\n=== 结束 ===");
}
