//! # c18_encapsulation：封装（Encapsulation）与"没有继承"的替代方案
//!
//! 运行：`cargo run -p lab --bin c18_encapsulation`
//!
//! 观察：
//! - `AveragedCollection` 把 `list` 和 `average` 藏起来，外部只能通过方法改动，
//!   所以缓存的平均值永远和列表同步。
//! - `Logger` 通过"组合 + 委托"复用 `Counter`，没有继承。
//! - trait 默认方法当 mixin 用：`Greeter` 只实现 `name()`，白得 `greet()`。
//!
//! 试着改改：
//! 1. 在 main 里写 `c.list.push(1)`：编译器报 E0616（私有字段）。
//! 2. 把 `average` 的 `fn update_average` 前面的私有性去掉再调用——能调，但你会发现
//!    外部可以绕开 `add` 导致缓存失效，这就是封装要防的事。
//! 3. 把 `impl Greeter for Dog` 里的 `name` 删掉：E0046（缺少必需方法）。

mod collection {
    /// 字段私有：模块外无法直接访问（Rust 的可见性单位是"模块"，不是"类"）。
    pub struct AveragedCollection {
        list: Vec<i32>,
        average: f64,
    }

    impl AveragedCollection {
        pub fn new() -> Self {
            Self {
                list: Vec::new(),
                average: 0.0,
            }
        }
        pub fn add(&mut self, v: i32) {
            self.list.push(v);
            self.update_average();
        }
        pub fn remove(&mut self) -> Option<i32> {
            let r = self.list.pop();
            if r.is_some() {
                self.update_average();
            }
            r
        }
        pub fn average(&self) -> f64 {
            self.average
        }
        // 私有：实现细节，以后换成增量算法也不会破坏调用方
        fn update_average(&mut self) {
            let total: i32 = self.list.iter().sum();
            self.average = if self.list.is_empty() {
                0.0
            } else {
                total as f64 / self.list.len() as f64
            };
        }
    }
}

use collection::AveragedCollection;

// ---- 组合 + 委托（delegation）：替代"继承一个基类" ----
#[derive(Default)]
struct Counter {
    n: u32,
}
impl Counter {
    fn bump(&mut self) -> u32 {
        self.n += 1;
        self.n
    }
}

#[derive(Default)]
struct Logger {
    counter: Counter, // has-a，而不是 is-a
}
impl Logger {
    fn log(&mut self, msg: &str) {
        let id = self.counter.bump(); // 委托
        println!("  [{id}] {msg}");
    }
}

// ---- trait 默认方法 = mixin ----
trait Greeter {
    fn name(&self) -> String; // 必须实现
    fn greet(&self) -> String {
        // 默认实现，实现者"免费"获得
        format!("你好，我是 {}", self.name())
    }
}
struct Dog;
struct Robot(u32);
impl Greeter for Dog {
    fn name(&self) -> String {
        "小狗".into()
    }
}
impl Greeter for Robot {
    fn name(&self) -> String {
        format!("机器人#{}", self.0)
    }
    // 也可以覆盖默认实现
    fn greet(&self) -> String {
        format!("BEEP. {}", self.name())
    }
}

fn main() {
    println!("== 1. 封装 ==");
    let mut c = AveragedCollection::new();
    for v in [1, 2, 3, 4] {
        c.add(v);
    }
    println!("平均值 = {}", c.average());
    println!("remove -> {:?}", c.remove());
    println!("平均值 = {}", c.average());

    println!("== 2. 组合 + 委托 ==");
    let mut l = Logger::default();
    l.log("启动");
    l.log("运行中");

    println!("== 3. 默认方法当 mixin ==");
    let gs: Vec<Box<dyn Greeter>> = vec![Box::new(Dog), Box::new(Robot(7))];
    for g in &gs {
        println!("  {}", g.greet());
    }
}
