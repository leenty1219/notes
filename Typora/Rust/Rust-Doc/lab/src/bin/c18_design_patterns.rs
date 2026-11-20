//! # c18_design_patterns：用 Rust 的方式写 策略 / 观察者 / 命令 / 访问者
//!
//! 运行：`cargo run -p lab --bin c18_design_patterns`
//!
//! 观察：
//! - 策略（Strategy）：泛型（静态）、`Box<dyn Fn>`（动态）、普通函数指针三种写法。
//! - 观察者（Observer）：用闭包做回调；注意 Rust 里"互相持有引用"很难，所以通常传闭包或用 channel。
//! - 命令（Command）：enum 当命令，天然支持撤销栈（undo）。
//! - 访问者（Visitor）：enum + match 往往比 OO 访问者更简单；trait 版给出对比。
//!
//! 试着改改：
//! 1. 在 `bus` 所在的块结束之前就 `println!("{log:?}")`：E0502（闭包还借着 log 的可变引用）。
//! 2. 给 `Command` 加一个新变体但不改 `apply`：E0004（match 不完整）——enum 的穷尽检查就是"免费的访问者完整性检查"。
//! 3. 把 `Visitor::visit_num` 的签名改掉，看所有实现者如何报错 E0053。

// ===== 1. 策略 =====
fn total_with_discount<F: Fn(f64) -> f64>(price: f64, strategy: F) -> f64 {
    strategy(price)
}

struct Checkout {
    // 运行时可替换的策略：动态分派
    pricing: Box<dyn Fn(f64) -> f64>,
}

fn half_off(p: f64) -> f64 {
    p * 0.5
}

// ===== 2. 观察者 =====
// 类型别名：给复杂类型起名（见 ch20-advanced-features 的 type alias 一节）
type Listener<'a> = Box<dyn FnMut(&str) + 'a>;

struct EventBus<'a> {
    // 'a：闭包可以借用外部变量
    listeners: Vec<Listener<'a>>,
}
impl<'a> EventBus<'a> {
    fn new() -> Self {
        Self {
            listeners: Vec::new(),
        }
    }
    fn subscribe(&mut self, f: impl FnMut(&str) + 'a) {
        self.listeners.push(Box::new(f));
    }
    fn publish(&mut self, ev: &str) {
        for l in &mut self.listeners {
            l(ev);
        }
    }
}

// ===== 3. 命令 + 撤销 =====
#[derive(Debug, Clone)]
enum Command {
    Insert(String),
    DeleteLast(usize),
}
struct Editor {
    text: String,
    history: Vec<(Command, String)>, // (命令, 执行前的快照)
}
impl Editor {
    fn apply(&mut self, c: Command) {
        let before = self.text.clone();
        match &c {
            Command::Insert(s) => self.text.push_str(s),
            Command::DeleteLast(n) => {
                let keep = self.text.chars().count().saturating_sub(*n);
                self.text = self.text.chars().take(keep).collect();
            }
        }
        self.history.push((c, before));
    }
    fn undo(&mut self) {
        if let Some((cmd, before)) = self.history.pop() {
            println!("  撤销 {cmd:?}");
            self.text = before;
        }
    }
}

// ===== 4. 访问者 =====
enum Expr {
    Num(i64),
    Add(Box<Expr>, Box<Expr>),
    Mul(Box<Expr>, Box<Expr>),
}
// 方式 A：直接 match（Rust 里最常见）
fn eval(e: &Expr) -> i64 {
    match e {
        Expr::Num(n) => *n,
        Expr::Add(a, b) => eval(a) + eval(b),
        Expr::Mul(a, b) => eval(a) * eval(b),
    }
}
// 方式 B：经典 Visitor trait。想给第三方 enum 加"多种遍历"时才值得
trait Visitor {
    type Out;
    fn visit_num(&mut self, n: i64) -> Self::Out;
    fn visit_add(&mut self, a: &Expr, b: &Expr) -> Self::Out;
    fn visit_mul(&mut self, a: &Expr, b: &Expr) -> Self::Out;
}
impl Expr {
    fn accept<V: Visitor>(&self, v: &mut V) -> V::Out {
        match self {
            Expr::Num(n) => v.visit_num(*n),
            Expr::Add(a, b) => v.visit_add(a, b),
            Expr::Mul(a, b) => v.visit_mul(a, b),
        }
    }
}
struct Printer;
impl Visitor for Printer {
    type Out = String;
    fn visit_num(&mut self, n: i64) -> String {
        n.to_string()
    }
    fn visit_add(&mut self, a: &Expr, b: &Expr) -> String {
        format!("({} + {})", a.accept(self), b.accept(self))
    }
    fn visit_mul(&mut self, a: &Expr, b: &Expr) -> String {
        format!("{} * {}", a.accept(self), b.accept(self))
    }
}
struct NodeCounter(usize);
impl Visitor for NodeCounter {
    type Out = ();
    fn visit_num(&mut self, _: i64) {
        self.0 += 1;
    }
    fn visit_add(&mut self, a: &Expr, b: &Expr) {
        self.0 += 1;
        a.accept(self);
        b.accept(self);
    }
    fn visit_mul(&mut self, a: &Expr, b: &Expr) {
        self.0 += 1;
        a.accept(self);
        b.accept(self);
    }
}

fn main() {
    println!("== 1. 策略 ==");
    println!("  泛型闭包: {}", total_with_discount(100.0, |p| p - 10.0));
    println!("  函数指针: {}", total_with_discount(100.0, half_off));
    let mut co = Checkout {
        pricing: Box::new(|p| p),
    };
    println!("  动态策略(原价): {}", (co.pricing)(100.0));
    co.pricing = Box::new(|p| p * 0.8);
    println!("  动态策略(8折): {}", (co.pricing)(100.0));

    println!("== 2. 观察者 ==");
    let mut log: Vec<String> = Vec::new();
    let mut count = 0;
    {
        let mut bus = EventBus::new();
        bus.subscribe(|e| log.push(format!("收到 {e}")));
        bus.subscribe(|_| count += 1);
        bus.publish("login");
        bus.publish("logout");
    } // bus 销毁，借用结束，log/count 才能再用
    println!("  log = {log:?}, count = {count}");

    println!("== 3. 命令与撤销 ==");
    let mut ed = Editor {
        text: String::new(),
        history: vec![],
    };
    ed.apply(Command::Insert("你好，世界".into()));
    ed.apply(Command::DeleteLast(2));
    println!("  当前: {}", ed.text);
    ed.undo();
    println!("  当前: {}", ed.text);
    ed.undo();
    println!("  当前: {:?}", ed.text);

    println!("== 4. 访问者 ==");
    let e = Expr::Mul(
        Box::new(Expr::Add(Box::new(Expr::Num(1)), Box::new(Expr::Num(2)))),
        Box::new(Expr::Num(4)),
    );
    println!("  eval = {}", eval(&e));
    println!("  打印 = {}", e.accept(&mut Printer));
    let mut nc = NodeCounter(0);
    e.accept(&mut nc);
    println!("  节点数 = {}", nc.0);
}
