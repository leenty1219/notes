//! # c09_validation —— 用类型做校验:Guess、newtype、TryFrom、FromStr(把"检查"前移到边界)
//!
//! 运行:`cargo run -p lab --bin c09_validation`
//!
//! 对应官方:ch09-03 Creating Custom Types for Validation(Guess 例子),以及
//! "When You Have More Information Than the Compiler"、"Guidelines for Error Handling"。
//! 对应文档:docs/ch09-error-handling.md 的「自定义类型做校验」「何时 panic」两节。
//!
//! ## 观察什么
//! - 书里的 `Guess::new` 在非法时 **panic**(违反契约 = 调用者的 bug);
//!   同一个类型还可以提供 `TryFrom`/`FromStr` 版本返回 `Result`(来自外部输入 = 预期会出错)。
//! - 字段私有 + 只能通过构造函数创建:类型本身就是"已校验"的证明。
//! - "解析而不是校验"(parse, don't validate):校验一次、把结果装进新类型,后面的函数不再重复检查。
//!
//! ## 试着改改
//! 1. 在 `main` 里写 `let g = guess::Guess { value: 1000 };`,看 **E0451**(字段 `value` 是私有的,
//!    外部无法绕过 `new` 直接构造)。这就是"把类型放进 mod、字段保持私有"的价值。
//! 2. 把 `Port::try_from(0)` 改成 `Port::try_from(70000u32)`,看错误变体的变化。
//! 3. 给 `Email::from_str` 增加"域名至少含一个点"的规则,并补一个失败样例。
//! 4. 把 `Guess::new` 的 `panic!` 换成返回 `Result`,看所有调用点要改成什么样。

use std::fmt;
use std::str::FromStr;

mod guess {
    /// 1..=100 之间的猜测。字段私有,外部只能通过 `new` 构造,所以只要拿到 Guess,它一定合法。
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct Guess {
        value: i32,
    }

    impl Guess {
        /// 违反契约(超出范围)就 panic —— 这是调用方的 bug。
        /// 文档里要写清楚"# Panics",标准库也这么做(例如 `Vec::insert`)。
        ///
        /// # Panics
        /// `value` 不在 1..=100 时 panic。
        pub fn new(value: i32) -> Guess {
            if !(1..=100).contains(&value) {
                panic!("Guess value must be between 1 and 100, got {value}.");
            }
            Guess { value }
        }

        /// 不想 panic 的版本:返回 Option / Result
        pub fn try_new(value: i32) -> Result<Guess, String> {
            if (1..=100).contains(&value) {
                Ok(Guess { value })
            } else {
                Err(format!("{value} 不在 1..=100 之内"))
            }
        }

        /// getter:因为字段是私有的,必须提供读取方法
        pub fn value(&self) -> i32 {
            self.value
        }
    }
}

use guess::Guess;

// ---------- newtype + TryFrom:端口号 ----------

#[derive(Debug, Clone, Copy, PartialEq)]
struct Port(u16);

#[derive(Debug, PartialEq)]
enum PortError {
    Zero,
    TooBig(u32),
}

impl fmt::Display for PortError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PortError::Zero => write!(f, "端口不能是 0"),
            PortError::TooBig(n) => write!(f, "端口 {n} 超过 65535"),
        }
    }
}
impl std::error::Error for PortError {}

impl TryFrom<u32> for Port {
    type Error = PortError;
    fn try_from(n: u32) -> Result<Self, Self::Error> {
        match n {
            0 => Err(PortError::Zero),
            1..=65535 => Ok(Port(n as u16)),
            _ => Err(PortError::TooBig(n)),
        }
    }
}

// ---------- newtype + FromStr:邮箱(只做最小检查) ----------

#[derive(Debug, PartialEq)]
struct Email(String);

#[derive(Debug, PartialEq)]
enum EmailError {
    MissingAt,
    EmptyPart,
}

impl FromStr for Email {
    type Err = EmailError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (user, domain) = s.split_once('@').ok_or(EmailError::MissingAt)?;
        if user.is_empty() || domain.is_empty() {
            return Err(EmailError::EmptyPart);
        }
        Ok(Email(s.to_ascii_lowercase()))
    }
}

/// 参数类型是 Email:这个函数里不需要、也不应该再校验一次
fn send_welcome(to: &Email) -> String {
    format!("已向 {} 发送欢迎邮件", to.0)
}

fn main() {
    step_guess();
    step_try_from();
    step_from_str();
    step_more_info_than_compiler();
}

fn step_guess() {
    println!("【步骤 1】Guess:字段私有 + 构造函数校验");
    let g = Guess::new(42);
    println!("  Guess::new(42).value() = {}", g.value());
    println!("  try_new(0)   = {:?}", Guess::try_new(0));
    println!("  try_new(100) = {:?}", Guess::try_new(100));

    // new(200) 会 panic —— 用 catch_unwind 观察而不让程序退出
    std::panic::set_hook(Box::new(|info| {
        println!("   [panic] {}", info.payload_as_str().unwrap_or("?"));
    }));
    let r = std::panic::catch_unwind(|| Guess::new(200));
    println!("  Guess::new(200) panic 了吗? {}", r.is_err());
    let _ = std::panic::take_hook(); // 恢复默认钩子
}

fn step_try_from() {
    println!("【步骤 2】TryFrom:来自外部的数据用 Result");
    for n in [8080_u32, 0, 70000] {
        match Port::try_from(n) {
            Ok(p) => println!("  {n} => 合法 {p:?}"),
            Err(e) => println!("  {n} => 非法:{e}"),
        }
    }
    // TryFrom 自动带来 try_into
    let p: Result<Port, _> = 443_u32.try_into();
    println!("  443.try_into() = {p:?}");

    // 标准库自己的数值 TryFrom:窄化转换要用 try_from 而不是 as
    println!("  u8::try_from(300_i32) = {:?}", u8::try_from(300_i32));
    println!(
        "  300_i32 as u8         = {}(as 会静默截断!)",
        300_i32 as u8
    );
}

fn step_from_str() {
    println!("【步骤 3】FromStr:parse::<Email>()");
    for s in ["Ann@Example.com", "no-at-sign", "@nouser.com", "user@"] {
        match s.parse::<Email>() {
            Ok(e) => println!("  {s:<16} => Ok,{}", send_welcome(&e)),
            Err(e) => println!("  {s:<16} => Err({e:?})"),
        }
    }
}

fn step_more_info_than_compiler() {
    println!("【步骤 4】你比编译器知道得更多时:unwrap/expect 是合理的");
    use std::net::IpAddr;
    // "127.0.0.1" 是字面量,明显合法,但 parse 返回 Result,编译器不知道
    // expect 的消息写"为什么不可能失败",而不是"失败了"
    let home: IpAddr = "127.0.0.1".parse().expect("硬编码的 IP 字面量一定合法");
    println!("  {home}");

    // 同理:刚检查过 is_some 再 unwrap(更好的写法是 if let / match,避免这类二次判断)
    fn show_max(v: &[i32]) {
        if !v.is_empty() {
            let max = v.iter().max().expect("刚检查过非空");
            println!("  max = {max}");
        }
    }
    show_max(&[3, 1, 2]);
    println!("  (更好的写法:let Some(max) = v.iter().max() else {{ return }};)");
}
