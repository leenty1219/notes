//! # c10_trait_std：标准库常用 trait 的手写实现 + UFCS + 孤儿规则的绕法
//!
//! 运行：`cargo run -p lab --bin c10_trait_std`
//!
//! 观察：PartialEq/Eq/PartialOrd/Ord/Hash 之间的一致性约束；运算符重载其实就是 `std::ops::*` trait；
//! 同名方法冲突要用 `<Type as Trait>::method` 消歧义。
//!
//! ## 试着改改
//! 1. 把 `Version` 的 `Hash` 改成哈希 `label`（`==` 仍忽略 label）：`HashSet` 去重数从 2 变成 3，这就是“a==b 必须 hash 相同”被破坏的后果（不会编译报错，是逻辑 bug）。
//! 2. 去掉 `Meters` 的 `Add` 实现后写 `m1 + m2`：E0369。
//! 3. 删掉 `impl Human { fn fly .. }` 固有方法后再写 `h.fly()`：E0034（多个同名候选，必须消歧义）。
//! 4. 写 `impl fmt::Display for Vec<String>`：E0117（孤儿规则），改用 `Wrapper(Vec<String>)`。

use std::cmp::Ordering;
use std::collections::{BTreeSet, HashSet};
use std::convert::TryFrom;
use std::fmt::{self, Display};
use std::hash::{Hash, Hasher};
use std::ops::{Add, AddAssign, Index, Mul, Neg};
use std::str::FromStr;

// ---------- 相等 / 排序 / 哈希 ----------
#[derive(Debug, Clone)]
struct Version {
    major: u32,
    minor: u32,
    label: String, // 不参与比较：“1.2-beta” 与 “1.2-rc” 视为同一版本
}
impl PartialEq for Version {
    fn eq(&self, o: &Self) -> bool {
        self.major == o.major && self.minor == o.minor
    }
}
impl Eq for Version {} // 空实现：承诺 == 是完全等价关系（自反）
impl Hash for Version {
    // 规则：a == b 则 hash(a) == hash(b)。所以只哈希参与 == 的字段。
    fn hash<H: Hasher>(&self, h: &mut H) {
        self.major.hash(h);
        self.minor.hash(h);
    }
}
impl PartialOrd for Version {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
        Some(self.cmp(o)) // 推荐写法：PartialOrd 委托给 Ord
    }
}
impl Ord for Version {
    fn cmp(&self, o: &Self) -> Ordering {
        self.major.cmp(&o.major).then(self.minor.cmp(&o.minor))
    }
}
fn v(major: u32, minor: u32, label: &str) -> Version {
    Version {
        major,
        minor,
        label: label.to_string(),
    }
}

/// PartialEq 的泛型参数：允许“不同类型之间比较”。
impl PartialEq<(u32, u32)> for Version {
    fn eq(&self, o: &(u32, u32)) -> bool {
        self.major == o.0 && self.minor == o.1
    }
}

// ---------- 运算符重载 ----------
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Meters(f64);
impl Add for Meters {
    type Output = Meters;
    fn add(self, o: Meters) -> Meters {
        Meters(self.0 + o.0)
    }
}
impl Mul<f64> for Meters {
    type Output = Meters; // Rhs 不同于 Self：Meters * f64
    fn mul(self, k: f64) -> Meters {
        Meters(self.0 * k)
    }
}
impl Mul<Meters> for f64 {
    type Output = Meters; // 反向 f64 * Meters 要在 f64 上实现（Meters 是本地类型，所以允许）
    fn mul(self, m: Meters) -> Meters {
        m * self
    }
}
impl Neg for Meters {
    type Output = Meters;
    fn neg(self) -> Meters {
        Meters(-self.0)
    }
}
impl AddAssign for Meters {
    fn add_assign(&mut self, o: Meters) {
        self.0 += o.0;
    }
}
impl<'a> Add<&'a Meters> for &'a Meters {
    type Output = Meters; // 为引用实现，避免 move/clone
    fn add(self, o: &Meters) -> Meters {
        Meters(self.0 + o.0)
    }
}
struct Polyline(Vec<Meters>);
impl Index<usize> for Polyline {
    type Output = Meters;
    fn index(&self, i: usize) -> &Meters {
        &self.0[i]
    }
}

// ---------- From / Into / TryFrom / FromStr / Display ----------
#[derive(Debug, PartialEq)]
struct Rgb(u8, u8, u8);
impl From<(u8, u8, u8)> for Rgb {
    fn from(t: (u8, u8, u8)) -> Self {
        Rgb(t.0, t.1, t.2)
    }
}
impl TryFrom<&str> for Rgb {
    type Error = String;
    fn try_from(s: &str) -> Result<Self, String> {
        let s = s.strip_prefix('#').ok_or("缺少 #")?;
        if s.len() != 6 {
            return Err(format!("长度应为 6，实际 {}", s.len()));
        }
        let p = |i: usize| u8::from_str_radix(&s[i..i + 2], 16).map_err(|e| e.to_string());
        Ok(Rgb(p(0)?, p(2)?, p(4)?))
    }
}
impl FromStr for Rgb {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, String> {
        Rgb::try_from(s)
    }
}
impl Display for Rgb {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "#{:02x}{:02x}{:02x}", self.0, self.1, self.2)
    }
}

// ---------- UFCS 与同名方法 ----------
trait Pilot {
    fn fly(&self) -> String;
    fn name() -> String; // 关联函数（无 self）
}
trait Wizard {
    fn fly(&self) -> String;
    fn name() -> String;
}
struct Human;
impl Pilot for Human {
    fn fly(&self) -> String {
        "这里是机长".into()
    }
    fn name() -> String {
        "飞行员".into()
    }
}
impl Wizard for Human {
    fn fly(&self) -> String {
        "起！".into()
    }
    fn name() -> String {
        "巫师".into()
    }
}
impl Human {
    fn fly(&self) -> String {
        "*疯狂挥手臂*".into() // 固有方法优先
    }
    fn name() -> String {
        "人类".into()
    }
}

// ---------- 孤儿规则的绕法：newtype ----------
struct Wrapper(Vec<String>);
impl Display for Wrapper {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{}]", self.0.join(", "))
    }
}
// 想要 Vec 的方法？实现 Deref
impl std::ops::Deref for Wrapper {
    type Target = Vec<String>;
    fn deref(&self) -> &Vec<String> {
        &self.0
    }
}

// ---------- 扩展 trait & sealed trait ----------
/// 扩展 trait：给外部类型 str 加方法（trait 是本地的，所以不违反孤儿规则）。
trait StrExt {
    fn shout(&self) -> String;
}
impl StrExt for str {
    fn shout(&self) -> String {
        self.to_uppercase() + "!"
    }
}

mod sealed {
    pub trait Sealed {}
    impl Sealed for u8 {}
    impl Sealed for u16 {}
}
/// 外部可以“使用” Bits，但不能“实现”它：因为 Sealed 在私有模块里。
pub trait Bits: sealed::Sealed {
    const BITS_COUNT: u32;
}
impl Bits for u8 {
    const BITS_COUNT: u32 = 8;
}
impl Bits for u16 {
    const BITS_COUNT: u32 = 16;
}
fn bits_of<T: Bits>() -> u32 {
    T::BITS_COUNT
}

/// 标记 trait：没有方法，只携带“这个类型满足某性质”的信息。
trait Validated {}
#[allow(dead_code)] // 演示用：字段故意不读
struct Email(String);
impl Validated for Email {}
fn send_to<T: Validated>(_: &T) {}

/// 编译期断言类型是 Send + Sync（auto trait）。
fn assert_send_sync<T: Send + Sync>() {}

fn main() {
    println!("[步骤1] 手写 PartialEq/Eq/Hash/Ord：label 不参与比较");
    let a = v(1, 2, "beta");
    let b = v(1, 2, "rc");
    println!("  a == b          : {}", a == b);
    println!("  a == (1, 2)     : {}", a == (1, 2));
    let set: HashSet<Version> = [a.clone(), b.clone(), v(2, 0, "")].into_iter().collect();
    println!("  HashSet 去重后大小 = {}", set.len());
    let sorted: BTreeSet<Version> = [v(2, 0, ""), v(1, 10, ""), v(1, 2, "")]
        .into_iter()
        .collect();
    let shown: Vec<_> = sorted
        .iter()
        .map(|x| format!("{}.{}", x.major, x.minor))
        .collect();
    println!("  BTreeSet 有序 = {shown:?}");
    println!(
        "  max = {:?}",
        sorted.iter().max().map(|x| (x.major, x.minor))
    );
    println!("  label 仍保留 = {}", a.label);

    println!("[步骤2] 运算符重载");
    let m1 = Meters(1.5);
    let m2 = Meters(2.0);
    let mut acc = m1 + m2;
    acc += Meters(0.5);
    println!("  m1+m2+0.5 = {acc:?}");
    println!(
        "  m1*2.0 = {:?}, 2.0*m1 = {:?}, -m1 = {:?}",
        m1 * 2.0,
        2.0 * m1,
        -m1
    );
    #[allow(clippy::op_ref)] // 故意演示“为引用实现运算符”：Meters 是 Copy 所以 clippy 建议去掉 &
    let by_ref = &m1 + &m2;
    println!("  &m1 + &m2 = {by_ref:?}（m1 仍可用：{m1:?}）");
    let line = Polyline(vec![m1, m2]);
    println!("  line[1] = {:?}", line[1]);

    println!("[步骤3] From / TryFrom / FromStr / Display");
    let c: Rgb = (255, 128, 0).into(); // 实现 From 白得 Into
    println!("  from tuple = {c}");
    println!("  try_from = {:?}", Rgb::try_from("#0a141e"));
    println!("  parse    = {:?}", "#zz0000".parse::<Rgb>());
    println!("  parse    = {:?}", "abc".parse::<Rgb>());
    println!(
        "  u8::try_from(300i32) = {:?}",
        u8::try_from(300i32).is_err()
    );

    println!("[步骤4] UFCS：同名方法消歧义");
    let h = Human;
    println!("  h.fly()           = {}", h.fly());
    println!("  Pilot::fly(&h)    = {}", Pilot::fly(&h));
    println!(
        "  <Human as Wizard>::fly(&h) = {}",
        <Human as Wizard>::fly(&h)
    );
    println!("  Human::name()     = {}", Human::name());
    println!("  <Human as Pilot>::name() = {}", <Human as Pilot>::name());
    println!(
        "  <Human as Wizard>::name() = {}",
        <Human as Wizard>::name()
    );

    println!("[步骤5] newtype 绕开孤儿规则 + Deref 借用 Vec 的方法");
    let w = Wrapper(vec!["a".into(), "b".into()]);
    println!("  {w}，len 来自 Deref = {}", w.len());

    println!("[步骤6] 扩展 trait / sealed / 标记 trait / auto trait");
    println!("  {}", "hello".shout());
    println!("  u8={} u16={}", bits_of::<u8>(), bits_of::<u16>());
    send_to(&Email("a@b.c".into()));
    assert_send_sync::<Version>();
    // assert_send_sync::<std::rc::Rc<i32>>(); // 取消注释：E0277，Rc 不是 Send
    println!("  Version 是 Send + Sync（编译通过即证明）");
}
