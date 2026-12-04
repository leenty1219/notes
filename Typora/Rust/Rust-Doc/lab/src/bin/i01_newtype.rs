//! # i01_newtype：Newtype 模式（单字段元组结构体）
//!
//! 运行：`cargo run -p lab --bin i01_newtype`
//!
//! 观察输出：
//! - 第 1 节：`Meters` 和 `Feet` 底层都是 f64，但编译器不让你混着加；
//! - 第 2 节：`UserId` / `OrderId` 不能互相传错；
//! - 第 3 节："parse, don't validate"：`Email::parse` 只在边界检查一次，之后的函数拿到 `Email` 就不用再检查；
//! - 第 4 节：孤儿规则的绕法：给 `Vec<String>` 包一层，才能给它实现 `Display`；
//! - 第 5 节：`Deref` 让 newtype 能直接调内部方法，但它是"伪继承"，容易让 API 失控；
//! - 第 6 节：零成本：`size_of` 相同。
//!
//! ## 试着改改
//! 1. 把第 1 节里 `let total = a + b;` 改成 `let total = a + Feet(1.0);`
//!    → 编译错误 E0308（expected `Meters`, found `Feet`）。
//! 2. 把第 2 节的 `ship(order)` 改成 `ship(user)`（把 UserId 传给要 OrderId 的函数）
//!    → 编译错误 E0308（expected `OrderId`, found `UserId`）。
//! 3. 在第 3 节的 `main` 里写 `let fake = Email("not-an-email".to_string());`
//!    → 编译错误 E0423（cannot initialize a tuple struct which contains private fields）；
//!    再把 `pub struct Email(String)` 改成 `pub struct Email(pub String)` 就能编译通过，
//!    这就是为什么"带不变量的 newtype 字段必须保持私有"。
//! 4. 把 `impl fmt::Display for Emails` 改成 `impl fmt::Debug for Emails`
//!    → 编译错误 E0277（`Emails` doesn't implement `std::fmt::Display`）。
//! 5. 在第 5 节写 `let mut s = Sorted::new(vec![1]); s.push(2);`
//!    → 编译错误 E0599（no method named `push` found for struct `Sorted`：Deref 到 `[i32]`，切片没有 push，Sorted 也没有 DerefMut）。

use std::collections::HashMap;
use std::fmt;
use std::ops::{Add, Deref};

// ---------- 1. 单位类型 ----------
// 火星气候探测器（Mars Climate Orbiter）就是因为磅力秒和牛顿秒混用坠毁的。
// 用 newtype 让编译器替你检查单位。
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
struct Meters(f64);

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
struct Feet(f64);

// 只给同类型实现 Add：Meters + Meters 可以，Meters + Feet 不行。
impl Add for Meters {
    type Output = Meters;
    fn add(self, rhs: Meters) -> Meters {
        Meters(self.0 + rhs.0)
    }
}

// 单位换算用 From，而不是让调用者手写 * 0.3048
impl From<Feet> for Meters {
    fn from(f: Feet) -> Meters {
        Meters(f.0 * 0.3048)
    }
}

// ---------- 2. 强类型 ID ----------
// 都是 u64，但语义不同。#[derive] 一整套，让它能当 HashMap 的 key。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct UserId(u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct OrderId(u64);

fn ship(order: OrderId) -> String {
    format!("订单 {} 已发货", order.0)
}

// ---------- 3. parse, don't validate ----------
// Rust 的隐私是"模块级"的：同一个模块里的代码能随便碰私有字段。
// 所以要想让"持有 Email 就一定合法"成立，必须把 Email 关进自己的 mod，字段不加 pub。
mod email {
    #[derive(Debug, Clone, PartialEq, Eq, Hash)]
    pub struct Email(String); // 字段私有 → 模块外既不能 Email("..") 构造，也不能 .0 读写

    #[derive(Debug, PartialEq, Eq)]
    pub enum EmailError {
        MissingAt,
        EmptyLocal,
        EmptyDomain,
    }

    impl Email {
        pub fn parse(s: &str) -> Result<Email, EmailError> {
            let (local, domain) = s.split_once('@').ok_or(EmailError::MissingAt)?;
            if local.is_empty() {
                return Err(EmailError::EmptyLocal);
            }
            if domain.is_empty() {
                return Err(EmailError::EmptyDomain);
            }
            Ok(Email(s.to_string()))
        }

        pub fn as_str(&self) -> &str {
            &self.0
        }

        // 模块内的方法可以放心假设 '@' 存在，不用再检查
        pub fn domain(&self) -> &str {
            self.0.split_once('@').map(|(_, d)| d).unwrap_or_default()
        }
    }
}

use email::Email;

// 这个函数的签名就是文档：它只接受已验证过的 Email，里面不必再校验
fn send_welcome(to: &Email) -> String {
    format!("欢迎邮件已发往 {}（域名 {}）", to.as_str(), to.domain())
}

// ---------- 4. 绕过孤儿规则 ----------
// 孤儿规则：trait 和类型至少有一个是自己 crate 的才能 impl。
// `impl Display for Vec<String>` 两个都是外来的 → E0117。包一层就合法了。
struct Emails(Vec<String>);

impl fmt::Display for Emails {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{}]", self.0.join(" | "))
    }
}

// ---------- 5. Deref newtype ----------
// 适合"智能指针"语义：Sorted 本质上就是一个只读的 Vec<i32>。
// 注意：只实现 Deref，不实现 DerefMut，否则外界可以 push 破坏有序性。
struct Sorted(Vec<i32>);

impl Sorted {
    fn new(mut v: Vec<i32>) -> Sorted {
        v.sort();
        Sorted(v)
    }
}

impl Deref for Sorted {
    type Target = [i32];
    fn deref(&self) -> &[i32] {
        &self.0
    }
}

fn main() {
    println!("== 1. 单位类型 ==");
    let a = Meters(100.0);
    let b = Meters(50.0);
    let total = a + b;
    println!("100m + 50m = {total:?}");
    let converted: Meters = Feet(10.0).into();
    println!("10 英尺 = {converted:?}");
    // 编译不过：let bad = a + Feet(1.0);

    println!("\n== 2. 强类型 ID ==");
    let user = UserId(7);
    let order = OrderId(7); // 数值一样，类型不同
    println!("{}", ship(order));
    // 编译不过：ship(user)
    let mut names: HashMap<UserId, &str> = HashMap::new();
    names.insert(user, "小明");
    println!("user={user:?} 的名字：{:?}", names.get(&user));

    println!("\n== 3. parse, don't validate ==");
    for input in ["a@b.com", "ab.com", "@b.com", "a@"] {
        match Email::parse(input) {
            Ok(e) => println!("{input:>8} → OK：{}", send_welcome(&e)),
            Err(err) => println!("{input:>8} → 拒绝：{err:?}"),
        }
    }

    println!("\n== 4. 孤儿规则的绕法 ==");
    let emails = Emails(vec!["a@x.com".to_string(), "b@y.com".to_string()]);
    println!("{emails}");

    println!("\n== 5. Deref newtype ==");
    let sorted = Sorted::new(vec![5, 1, 4, 2]);
    // 下面这些方法都来自 [i32]，通过自动 Deref 直接可用
    println!(
        "len={} first={:?} max={:?}",
        sorted.len(),
        sorted.first(),
        sorted.iter().max()
    );
    println!(
        "contains(4)? {}  binary_search(4)={:?}",
        sorted.contains(&4),
        sorted.binary_search(&4)
    );
    // 编译不过：sorted.push(1)  —— [i32] 没有 push，Sorted 也没有 DerefMut

    println!("\n== 6. 零成本 ==");
    println!(
        "size_of::<f64>={} size_of::<Meters>={} size_of::<UserId>={}",
        size_of::<f64>(),
        size_of::<Meters>(),
        size_of::<UserId>()
    );
    println!(
        "size_of::<Option<Email>>={}（Email 里的 String 有空指针优化）",
        size_of::<Option<Email>>()
    );
    assert_eq!(size_of::<Meters>(), size_of::<f64>());
}
