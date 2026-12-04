//! # c20_advanced_traits：关联类型、默认泛型参数与运算符重载、完全限定语法、supertrait、newtype
//!
//! 运行：`cargo run -p lab --bin c20_advanced_traits`
//!
//! 观察：
//! - 关联类型 vs 泛型参数：`Iterator::Item` 为什么不是 `Iterator<T>`。
//! - 运算符重载：`Add Sub Mul Neg Index IndexMut AddAssign PartialEq PartialOrd`，以及默认类型参数 `Add<Rhs=Self>`。
//! - 同名方法冲突时的完全限定语法 `<Type as Trait>::method`。
//! - supertrait（`trait A: B`）、newtype 绕开孤儿规则（给 `Vec<String>` 实现 `Display`）、`Deref` newtype。
//!
//! 试着改改：
//! 1. 对 `Pilot`/`Wizard` 的 `Human` 调 `h.fly()`：优先调用类型自己的固有方法；删掉固有方法后会变成 E0034（歧义）。
//! 2. 直接 `impl fmt::Display for Vec<String>`：E0117（孤儿规则）。
//! 3. 把 `impl Add<Meters> for Millimeters` 删除再计算 `Millimeters(500) + Meters(2)`：E0369（cannot add `Meters` to `Millimeters`）。
//! 4. 删掉 `P` 的 `impl fmt::Display`，保留 `impl OutlinePrint for P {}`：E0277（supertrait 约束没满足）。

use std::cmp::Ordering;
use std::fmt;
use std::ops::{Add, AddAssign, Deref, DerefMut, Index, IndexMut, Mul, Neg, Sub};

// ===== 1. 关联类型 =====
trait Container {
    type Item; // 每个实现者只有一个 Item，调用者不用写泛型参数
    fn first(&self) -> Option<&Self::Item>;
}
struct Stack(Vec<i32>);
impl Container for Stack {
    type Item = i32;
    fn first(&self) -> Option<&i32> {
        self.0.first()
    }
}
// 对比：泛型 trait 允许同一类型多次实现（From<A> / From<B>）
fn show_first<C: Container>(c: &C) -> String
where
    C::Item: fmt::Debug,
{
    format!("{:?}", c.first())
}

// ===== 2. 运算符重载 =====
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct V2 {
    x: f64,
    y: f64,
}
impl Add for V2 {
    type Output = V2;
    fn add(self, o: V2) -> V2 {
        V2 {
            x: self.x + o.x,
            y: self.y + o.y,
        }
    }
}
impl Sub for V2 {
    type Output = V2;
    fn sub(self, o: V2) -> V2 {
        V2 {
            x: self.x - o.x,
            y: self.y - o.y,
        }
    }
}
impl Mul<f64> for V2 {
    // Rhs 不是 Self：向量 * 标量
    type Output = V2;
    fn mul(self, k: f64) -> V2 {
        V2 {
            x: self.x * k,
            y: self.y * k,
        }
    }
}
impl Mul<V2> for f64 {
    // 反过来：标量 * 向量（给外部类型 f64 实现，但 V2 是本地类型，不违反孤儿规则）
    type Output = V2;
    fn mul(self, v: V2) -> V2 {
        v * self
    }
}
impl Neg for V2 {
    type Output = V2;
    fn neg(self) -> V2 {
        V2 {
            x: -self.x,
            y: -self.y,
        }
    }
}
impl AddAssign for V2 {
    fn add_assign(&mut self, o: V2) {
        self.x += o.x;
        self.y += o.y;
    }
}
// 引用版本：避免为了相加而 clone
impl Add for &V2 {
    type Output = V2;
    fn add(self, o: &V2) -> V2 {
        *self + *o
    }
}

// 默认类型参数 Add<Rhs = Self> 的价值：自定义 Rhs
#[derive(Debug)]
struct Millimeters(u32);
struct Meters(u32);
impl Add<Meters> for Millimeters {
    type Output = Millimeters;
    fn add(self, o: Meters) -> Millimeters {
        Millimeters(self.0 + o.0 * 1000)
    }
}

// Index / IndexMut
struct Grid {
    w: usize,
    cells: Vec<char>,
}
impl Index<(usize, usize)> for Grid {
    type Output = char;
    fn index(&self, (r, c): (usize, usize)) -> &char {
        &self.cells[r * self.w + c]
    }
}
impl IndexMut<(usize, usize)> for Grid {
    fn index_mut(&mut self, (r, c): (usize, usize)) -> &mut char {
        &mut self.cells[r * self.w + c]
    }
}

// PartialEq / PartialOrd 手写：按版本号比较，忽略 build 字段
struct Version {
    major: u32,
    minor: u32,
    #[allow(dead_code)]
    build: u32,
}
impl PartialEq for Version {
    fn eq(&self, o: &Self) -> bool {
        self.major == o.major && self.minor == o.minor
    }
}
impl PartialOrd for Version {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
        Some(self.major.cmp(&o.major).then(self.minor.cmp(&o.minor)))
    }
}

// ===== 3. 完全限定语法 =====
trait Pilot {
    fn fly(&self) -> String;
}
trait Wizard {
    fn fly(&self) -> String;
}
struct Human;
impl Pilot for Human {
    fn fly(&self) -> String {
        "机长广播：这里是机长".into()
    }
}
impl Wizard for Human {
    fn fly(&self) -> String {
        "上升！".into()
    }
}
impl Human {
    fn fly(&self) -> String {
        "*疯狂挥手臂*".into()
    }
}
// 没有 self 的关联函数：只能用完全限定语法
trait Animal {
    fn baby_name() -> String;
}
struct Dog;
impl Dog {
    fn baby_name() -> String {
        "Spot".into()
    }
}
impl Animal for Dog {
    fn baby_name() -> String {
        "puppy".into()
    }
}

// ===== 4. supertrait =====
trait OutlinePrint: fmt::Display {
    fn outline_print(&self) {
        let s = self.to_string(); // 能用 to_string 是因为 supertrait Display
        let len = s.chars().count();
        println!("  {}", "*".repeat(len + 4));
        println!("  * {s} *");
        println!("  {}", "*".repeat(len + 4));
    }
}
struct P(i32, i32);
impl fmt::Display for P {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "({}, {})", self.0, self.1)
    }
}
impl OutlinePrint for P {}

// ===== 5. newtype =====
struct Wrapper(Vec<String>);
impl fmt::Display for Wrapper {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "[{}]", self.0.join(", "))
    }
}
// Deref newtype：让包装类型"看起来像"内部类型（谨慎使用，见文档的 Deref 滥用警告）
impl Deref for Wrapper {
    type Target = Vec<String>;
    fn deref(&self) -> &Vec<String> {
        &self.0
    }
}
impl DerefMut for Wrapper {
    fn deref_mut(&mut self) -> &mut Vec<String> {
        &mut self.0
    }
}

fn main() {
    println!("== 1. 关联类型 ==");
    println!("  first = {}", show_first(&Stack(vec![9, 8])));

    println!("== 2. 运算符 ==");
    let a = V2 { x: 1.0, y: 2.0 };
    let b = V2 { x: 3.0, y: 4.0 };
    println!("  a+b = {:?}", a + b);
    println!("  b-a = {:?}", b - a);
    println!("  a*3 = {:?}, 3*a = {:?}", a * 3.0, 3.0 * a);
    println!("  -a = {:?}", -a);
    #[allow(clippy::op_ref)] // 故意：演示 impl Add for &V2
    let sum_ref = &a + &b;
    println!("  &a+&b = {:?}", sum_ref);
    let mut c = V2::default();
    c += a;
    c += b;
    println!("  c = {c:?}, c==a+b ? {}", c == a + b);
    println!(
        "  Millimeters(500)+Meters(2) = {:?}",
        Millimeters(500) + Meters(2)
    );
    let mut g = Grid {
        w: 3,
        cells: vec!['.'; 9],
    };
    g[(1, 2)] = '#';
    println!("  g[(1,2)] = {}, g[(0,0)] = {}", g[(1, 2)], g[(0, 0)]);
    let v1 = Version {
        major: 1,
        minor: 2,
        build: 100,
    };
    let v2 = Version {
        major: 1,
        minor: 2,
        build: 999,
    };
    let v3 = Version {
        major: 1,
        minor: 10,
        build: 1,
    };
    println!(
        "  v1==v2 {} v1<v3 {} v3>=v2 {}",
        v1 == v2,
        v1 < v3,
        v3 >= v2
    );

    println!("== 3. 完全限定语法 ==");
    let h = Human;
    println!("  h.fly()           -> {}", h.fly());
    println!("  Pilot::fly(&h)    -> {}", Pilot::fly(&h));
    println!(
        "  <Human as Wizard>::fly(&h) -> {}",
        <Human as Wizard>::fly(&h)
    );
    println!("  Dog::baby_name()  -> {}", Dog::baby_name());
    println!(
        "  <Dog as Animal>::baby_name() -> {}",
        <Dog as Animal>::baby_name()
    );

    println!("== 4. supertrait ==");
    P(1, 3).outline_print();

    println!("== 5. newtype ==");
    let mut w = Wrapper(vec!["hello".into(), "world".into()]);
    println!("  w = {w}");
    w.push("!".into()); // DerefMut：直接用 Vec 的方法
    println!("  len = {}（来自 Deref -> Vec），w = {w}", w.len());
}
