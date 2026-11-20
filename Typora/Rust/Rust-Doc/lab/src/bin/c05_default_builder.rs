//! # c05_default_builder：Default、结构体更新、字段私有、getter/setter 约定、Builder 预览
//!
//! 运行：`cargo run -p lab --bin c05_default_builder`
//!
//! ## 观察什么
//! - `Default` + `..Default::default()`：配置类结构体最舒服的构造方式。
//! - 字段私有 + 构造函数校验：`Temperature::new` 永远造不出非法值；外部只能通过方法访问。
//! - getter 不加 `get_` 前缀（`name()` 而不是 `get_name()`）；setter 用 `set_xxx`；可变访问器用 `xxx_mut()`；布尔用 `is_`/`has_`。
//! - Builder 模式：链式调用、`build()` 里集中校验并返回 `Result`。
//!
//! ## 试着改改
//! 1. 在 `main` 里直接写 `Temperature { celsius: 9999.0 }` → E0451（field `celsius` of struct `Temperature` is private）。
//! 2. 在 `main` 里读 `t.celsius` → E0616（field `celsius` of struct `Temperature` is private）。
//! 3. 给 `Server` 结构体加 `#[derive(Default)]` 但其中某字段类型没实现 Default → E0277。
//! 4. 在 builder 方法里把 `mut self` 改成 `&mut self`，观察链式调用写法的区别（需要 `let mut b = ...; b.port(1);`）。
//! 5. `ServerBuilder::new("")` 后 build → 返回 Err，试着改成别的校验规则。

fn step(n: u32, title: &str) {
    println!("\n── 步骤 {n}：{title} ──");
}

// ── 1. Default + 更新语法：「只写我关心的字段」 ──
#[derive(Debug, Clone, PartialEq)]
struct Config {
    host: String,
    port: u16,
    verbose: bool,
    retries: u32,
}

/// 手写 Default：默认值不是「全零」时就要手写。
impl Default for Config {
    fn default() -> Self {
        Config {
            host: "localhost".to_string(),
            port: 8080,
            verbose: false,
            retries: 3,
        }
    }
}

// ── 2. 私有字段 + 受控构造 ──
mod temperature {
    /// 摄氏温度，必须在绝对零度以上。字段私有 → 只有本模块能直接构造，外界只能走 new。
    #[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
    pub struct Temperature {
        celsius: f64,
    }

    impl Temperature {
        pub const ABSOLUTE_ZERO: f64 = -273.15;

        pub fn new(celsius: f64) -> Result<Self, String> {
            if celsius < Self::ABSOLUTE_ZERO {
                Err(format!("{celsius} °C 低于绝对零度"))
            } else {
                Ok(Temperature { celsius })
            }
        }

        /// getter：不加 get_ 前缀（Rust API 指南 C-GETTER）
        pub fn celsius(&self) -> f64 {
            self.celsius
        }

        /// 转换类方法：as_（廉价、借用→借用）/ to_（昂贵或返回新值）/ into_（消耗 self）
        pub fn to_fahrenheit(self) -> f64 {
            self.celsius * 9.0 / 5.0 + 32.0
        }

        /// setter：命名 set_xxx，并继续保持不变式。
        pub fn set_celsius(&mut self, c: f64) -> Result<(), String> {
            *self = Self::new(c)?;
            Ok(())
        }

        /// 布尔 getter：is_ / has_
        pub fn is_freezing(&self) -> bool {
            self.celsius <= 0.0
        }
    }
}

use temperature::Temperature;

// ── 3. getter / setter / xxx_mut 约定 ──
#[derive(Debug, Default)]
struct Profile {
    name: String,
    tags: Vec<String>,
    verified: bool,
}

impl Profile {
    fn name(&self) -> &str {
        &self.name // 返回 &str 而不是 &String
    }
    fn set_name(&mut self, name: impl Into<String>) {
        self.name = name.into(); // impl Into<String>：&str / String 都能传
    }
    fn tags(&self) -> &[String] {
        &self.tags
    }
    fn tags_mut(&mut self) -> &mut Vec<String> {
        &mut self.tags // xxx_mut：交出可变引用
    }
    fn is_verified(&self) -> bool {
        self.verified
    }
}

// ── 4. Builder 模式（预览）──
#[derive(Debug)]
struct Server {
    host: String,
    port: u16,
    workers: usize,
    tls: bool,
}

struct ServerBuilder {
    host: String,
    port: u16,
    workers: usize,
    tls: bool,
}

impl ServerBuilder {
    fn new(host: impl Into<String>) -> Self {
        ServerBuilder {
            host: host.into(),
            port: 80,
            workers: 4,
            tls: false,
        }
    }
    // 「按值 self + 返回 Self」的写法：一条链走到底，中途不能留下半成品引用
    fn port(mut self, port: u16) -> Self {
        self.port = port;
        self
    }
    fn workers(mut self, n: usize) -> Self {
        self.workers = n;
        self
    }
    fn tls(mut self, on: bool) -> Self {
        self.tls = on;
        self
    }
    /// 集中校验：这就是 builder 的价值——「构造出来的 Server 必然合法」
    fn build(self) -> Result<Server, String> {
        if self.host.is_empty() {
            return Err("host 不能为空".to_string());
        }
        if self.workers == 0 {
            return Err("workers 至少为 1".to_string());
        }
        Ok(Server {
            host: self.host,
            port: self.port,
            workers: self.workers,
            tls: self.tls,
        })
    }
}

fn main() {
    println!("=== Default / 私有字段 / getter 约定 / Builder ===");

    step(1, "Default 与结构体更新语法");
    let c1 = Config::default();
    println!("  默认：{c1:?}");
    let c2 = Config {
        port: 9000,
        verbose: true,
        ..Default::default()
    };
    println!("  只改 port 和 verbose：{c2:?}");
    println!("  c1 == c2 ? {}", c1 == c2);

    step(2, "字段私有 + 受控构造");
    let t = Temperature::new(25.0).unwrap();
    println!(
        "  25°C = {:.1}°F，is_freezing = {}",
        t.to_fahrenheit(),
        t.is_freezing()
    );
    println!("  非法值：{:?}", Temperature::new(-500.0));
    let mut t2 = Temperature::new(10.0).unwrap();
    println!(
        "  set_celsius(-1) → {:?}，is_freezing = {}",
        t2.set_celsius(-1.0),
        t2.is_freezing()
    );
    println!(
        "  set_celsius(-999) → {:?}（失败时保持原值 {}）",
        t2.set_celsius(-999.0),
        t2.celsius()
    );
    // let bad = Temperature { celsius: 9999.0 }; // ← E0451：字段私有，连构造都不行
    // println!("{}", t.celsius);                  // ← E0616：字段私有，读也不行
    println!("  绝对零度常量：{}", Temperature::ABSOLUTE_ZERO);

    step(3, "getter / setter / xxx_mut 命名约定");
    let mut p = Profile::default();
    p.set_name("小李");
    p.set_name(String::from("小李同学"));
    p.tags_mut().push("rust".into());
    p.tags_mut().push("ios".into());
    println!(
        "  name() = {}，tags() = {:?}，is_verified() = {}",
        p.name(),
        p.tags(),
        p.is_verified()
    );
    println!(
        "  约定速记：name() / set_name() / name_mut() / is_xxx() / has_xxx()；不要写 get_name()"
    );

    step(4, "Builder：链式 + build() 校验");
    let ok = ServerBuilder::new("example.com")
        .port(443)
        .tls(true)
        .workers(8)
        .build();
    println!("  合法：{ok:?}");
    let bad = ServerBuilder::new("").build();
    println!("  host 为空：{bad:?}");
    let bad2 = ServerBuilder::new("x").workers(0).build();
    println!("  workers 为 0：{bad2:?}");
    if let Ok(s) = ok {
        println!(
            "  读取字段：{}:{} workers={} tls={}",
            s.host, s.port, s.workers, s.tls
        );
    }
    println!(
        "  真实项目里常用 derive 宏（derive_builder / bon / typed-builder）自动生成，见 x03-community-crates.md"
    );

    println!("\n=== 结束 ===");
}
