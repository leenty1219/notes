//! 用闭包实现经典设计模式: 策略 (strategy)、命令 (command + undo)、观察者 (observer)、
//! 依赖注入 (DI via generics / trait object)。
//!
//! 运行: `cargo run -p lab --bin i18_closure_strategy`
//!
//! 观察输出:
//! - `== 1 ==` 策略: 同一个 `Pricer` 用 (a) 泛型 `F: Fn` 静态分发 (b) `Box<dyn Fn>` 运行时切换。
//! - `== 2 ==` 策略: 实现了 trait 的具名策略 vs 闭包策略，什么时候用哪个。
//! - `== 3 ==` 命令: 每个命令是一对闭包 (do, undo)，放进 `Vec` 就有了撤销栈。
//! - `== 4 ==` 观察者: `Vec<Box<dyn FnMut(&Event)>>`，订阅返回 id，可取消订阅。
//! - `== 5 ==` 观察者的借用问题: 回调想修改外部状态，用 `Rc<RefCell<_>>` / `Rc<Cell<_>>` 或 channel。
//! - `== 6 ==` DI: 业务逻辑依赖 trait (`Notifier`)，生产用真实现，测试/演示用假实现。
//!
//! 试着改改:
//! 1. 在 `section_observer` 里把订阅 A 的两行换成
//!    `let mut local_vec: Vec<String> = vec![]; let id_a = bus.subscribe(|e| local_vec.push(format!("A saw {e:?}")));`:
//!    E0373 `closure may outlive the current function, but it borrows `local_vec``
//!    (回调要存进 `Box<dyn FnMut + 'static>`，不能借用栈上局部变量，需要 `move` + `Rc<RefCell<_>>`)。
//! 2. 把 `Bus::subscribe` 的 `F: FnMut(&Event) + 'static` 去掉 `+ 'static`:
//!    E0310 `the parameter type `F` may not live long enough` (因为要装进 `Box<dyn FnMut(&Event)>`，默认 `'static`)。
//! 3. 在 `section_command` 里把 `redo: Box::new(move || d1....)` 的 `move` 去掉:
//!    E0597 `d1` does not live long enough (`coercion requires that `d1` is borrowed for `'static``)。
//! 4. 在 `section_strategy_closure` 里把 `tenth_off` 和 `flat_five` 放进同一个 `vec![..]`:
//!    E0308 mismatched types (两个闭包是两个不同的类型，`Pricer<{closure#1}>` vs `Pricer<{closure#2}>`);
//!    这就是什么时候该改用 `Box<dyn Fn>`。
//! 5. 把 `FnCompressor("upper", |s: &str| ..)` 里的 `: &str` 去掉: E0282 type annotations needed
//!    (闭包参数没有 `F: Fn(&str)` 约束可推断，因为约束写在 `impl` 上而不是结构体上)。

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

// ---------------------------------------------------------------------------
// 1. 策略: 泛型 vs Box<dyn Fn>
// ---------------------------------------------------------------------------

/// 泛型版: 零开销、可内联，但每个策略是不同类型。
struct Pricer<F: Fn(u32) -> u32> {
    discount: F,
}

impl<F: Fn(u32) -> u32> Pricer<F> {
    fn price(&self, cents: u32) -> u32 {
        (self.discount)(cents)
    }
}

/// dyn 版: 可以运行时替换、放进集合，代价是一次间接调用 + 堆分配。
struct DynPricer {
    discount: Box<dyn Fn(u32) -> u32>,
}

impl DynPricer {
    fn price(&self, cents: u32) -> u32 {
        (self.discount)(cents)
    }
    fn set(&mut self, f: impl Fn(u32) -> u32 + 'static) {
        self.discount = Box::new(f);
    }
}

fn section_strategy_closure() {
    println!("== 1. 策略: 泛型 vs Box<dyn Fn> ==");
    let tenth_off = Pricer {
        discount: |c| c - c / 10,
    };
    let flat_five = Pricer {
        discount: |c| c.saturating_sub(500),
    };
    println!(
        "  泛型: 10% off 2000 => {}, flat 500 off 2000 => {}",
        tenth_off.price(2000),
        flat_five.price(2000)
    );

    let mut p = DynPricer {
        discount: Box::new(|c| c),
    };
    println!("  dyn : 无折扣 2000 => {}", p.price(2000));
    let rate = 25; // 捕获环境变量 (move 进闭包)
    p.set(move |c| c - c * rate / 100);
    println!("  dyn : 运行时换成 {rate}% off => {}", p.price(2000));

    // 一组策略放进 HashMap，按名字选择: 典型的"命令分发表"
    let mut table: HashMap<&str, Box<dyn Fn(u32) -> u32>> = HashMap::new();
    table.insert("none", Box::new(|c| c));
    table.insert("half", Box::new(|c| c / 2));
    table.insert("flat", Box::new(|c| c.saturating_sub(500)));
    let mut names: Vec<_> = table.keys().copied().collect();
    names.sort_unstable();
    for name in names {
        println!("  表驱动 {name:<5} => {}", table[name](1200));
    }
}

// ---------------------------------------------------------------------------
// 2. 具名策略 trait vs 闭包
// ---------------------------------------------------------------------------

trait Compressor {
    fn name(&self) -> &str;
    fn compress(&self, data: &str) -> String;
}

/// 有状态/需要多个方法/要有名字的策略，用 trait。
struct RunLength;
impl Compressor for RunLength {
    fn name(&self) -> &str {
        "run-length"
    }
    fn compress(&self, data: &str) -> String {
        let mut out = String::new();
        let mut chars = data.chars().peekable();
        while let Some(c) = chars.next() {
            let mut n = 1;
            while chars.peek() == Some(&c) {
                chars.next();
                n += 1;
            }
            out.push_str(&format!("{n}{c}"));
        }
        out
    }
}

/// 让任意闭包也能当 Compressor: 给 `F: Fn(&str) -> String` 做 blanket impl。
struct FnCompressor<F>(&'static str, F);
impl<F: Fn(&str) -> String> Compressor for FnCompressor<F> {
    fn name(&self) -> &str {
        self.0
    }
    fn compress(&self, data: &str) -> String {
        (self.1)(data)
    }
}

fn pack(c: &dyn Compressor, data: &str) -> String {
    format!("{} -> {}", c.name(), c.compress(data))
}

fn section_strategy_trait() {
    println!("\n== 2. 具名策略 trait + 闭包适配 ==");
    println!("  {}", pack(&RunLength, "aaabccdddd"));
    println!(
        "  {}",
        pack(
            &FnCompressor("upper", |s: &str| s.to_uppercase()),
            "aaabccdddd"
        )
    );
    println!(
        "  {}",
        pack(
            &FnCompressor("dedup", |s: &str| {
                let mut v: Vec<char> = s.chars().collect();
                v.dedup();
                v.into_iter().collect()
            }),
            "aaabccdddd"
        )
    );
}

// ---------------------------------------------------------------------------
// 3. 命令 + 撤销
// ---------------------------------------------------------------------------

struct Command {
    label: String,
    redo: Box<dyn FnMut()>,
    undo: Box<dyn FnMut()>,
}

#[derive(Default)]
struct CommandStack {
    done: Vec<Command>,
}

impl CommandStack {
    fn run(&mut self, mut cmd: Command) {
        (cmd.redo)();
        self.done.push(cmd);
    }
    fn undo(&mut self) -> bool {
        // pop: 命令的所有权从栈里移出来再调用 undo
        match self.done.pop() {
            Some(mut cmd) => {
                println!("    undo {}", cmd.label);
                (cmd.undo)();
                true
            }
            None => false,
        }
    }
}

fn section_command() {
    println!("\n== 3. 命令: 一对闭包 (redo, undo) ==");
    // 共享的文档状态: 命令闭包要修改它，所以用 Rc<RefCell<_>>
    let doc = Rc::new(RefCell::new(String::new()));
    let mut stack = CommandStack::default();

    let append = |text: &'static str| {
        let (d1, d2) = (Rc::clone(&doc), Rc::clone(&doc));
        Command {
            label: format!("append {text:?}"),
            redo: Box::new(move || d1.borrow_mut().push_str(text)),
            undo: Box::new(move || {
                let mut d = d2.borrow_mut();
                let new_len = d.len() - text.len();
                d.truncate(new_len);
            }),
        }
    };

    stack.run(append("Hello"));
    stack.run(append(", "));
    stack.run(append("world"));
    println!("  执行三条命令后 doc = {:?}", doc.borrow());
    stack.undo();
    println!("  undo 一次后     doc = {:?}", doc.borrow());
    while stack.undo() {}
    println!("  全部 undo 后    doc = {:?}", doc.borrow());
}

// ---------------------------------------------------------------------------
// 4. 观察者
// ---------------------------------------------------------------------------

#[derive(Debug, Clone)]
enum Event {
    Created(String),
    Deleted(String),
}

type Handler = Box<dyn FnMut(&Event)>;

#[derive(Default)]
struct Bus {
    next_id: u32,
    handlers: Vec<(u32, Handler)>,
}

impl Bus {
    /// `'static`: 闭包被存进 Box<dyn FnMut + 'static>，所以不能借用栈上的局部变量，只能 move 进去。
    fn subscribe<F: FnMut(&Event) + 'static>(&mut self, f: F) -> u32 {
        self.next_id += 1;
        self.handlers.push((self.next_id, Box::new(f)));
        self.next_id
    }
    fn unsubscribe(&mut self, id: u32) -> bool {
        let before = self.handlers.len();
        self.handlers.retain(|(i, _)| *i != id);
        self.handlers.len() != before
    }
    fn publish(&mut self, e: &Event) {
        for (_, h) in &mut self.handlers {
            h(e);
        }
    }
}

fn section_observer() {
    println!("\n== 4. 观察者: Vec<Box<dyn FnMut(&Event)>> ==");
    let log: Rc<RefCell<Vec<String>>> = Rc::default();
    let created = Rc::new(Cell::new(0u32));

    let mut bus = Bus::default();
    let log_for_a = Rc::clone(&log);
    let id_a = bus.subscribe(move |e| log_for_a.borrow_mut().push(format!("A saw {e:?}")));
    let created2 = Rc::clone(&created);
    let _id_b = bus.subscribe(move |e| {
        if let Event::Created(_) = e {
            created2.set(created2.get() + 1);
        }
    });
    // FnMut: 闭包自己拥有的计数器也可以变
    let mut seen = 0;
    bus.subscribe(move |_| {
        seen += 1;
        println!("    C: 这是我看到的第 {seen} 个事件");
    });

    bus.publish(&Event::Created("a.txt".into()));
    bus.publish(&Event::Deleted("a.txt".into()));
    println!("  A 取消订阅: {}", bus.unsubscribe(id_a));
    bus.publish(&Event::Created("b.txt".into()));
    println!("  log     = {:?}", log.borrow());
    println!("  created = {} (B 一直在数)", created.get());
}

// ---------------------------------------------------------------------------
// 5. 回调里需要"回头改"自己的拥有者
// ---------------------------------------------------------------------------

fn section_observer_alt() {
    println!("\n== 5. 观察者的替代: 把事件收集起来再处理 ==");
    // 回调只做"记下来"，事件循环拥有状态并统一处理: 避免 Rc<RefCell> 满天飞。
    let mut queue: Vec<Event> = Vec::new();
    let mut emit = |e: Event| queue.push(e);
    emit(Event::Created("x".into()));
    emit(Event::Deleted("y".into()));
    let mut files = vec!["y".to_string()];
    for e in queue.drain(..) {
        match e {
            Event::Created(n) => files.push(n),
            Event::Deleted(n) => files.retain(|f| *f != n),
        }
    }
    println!("  处理后 files = {files:?}");
}

// ---------------------------------------------------------------------------
// 6. DI
// ---------------------------------------------------------------------------

trait Notifier {
    fn notify(&self, to: &str, msg: &str);
}

struct ConsoleNotifier;
impl Notifier for ConsoleNotifier {
    fn notify(&self, to: &str, msg: &str) {
        println!("    [console] to={to}: {msg}");
    }
}

/// 假实现: 记录收到的消息，测试里可以断言。
#[derive(Default)]
struct RecordingNotifier {
    sent: RefCell<Vec<(String, String)>>,
}
impl Notifier for RecordingNotifier {
    fn notify(&self, to: &str, msg: &str) {
        self.sent.borrow_mut().push((to.into(), msg.into()));
    }
}

/// 泛型注入: 静态分发，类型在编译期确定。
struct Signup<N: Notifier> {
    notifier: N,
}

impl<N: Notifier> Signup<N> {
    fn register(&self, user: &str) {
        self.notifier.notify(user, "welcome!");
    }
}

/// 引用注入: 不拥有依赖，也不关心具体类型 (`&dyn`)。
fn farewell(n: &dyn Notifier, user: &str) {
    n.notify(user, "bye");
}

fn section_di() {
    println!("\n== 6. DI: 依赖 trait，不依赖具体类型 ==");
    Signup {
        notifier: ConsoleNotifier,
    }
    .register("alice");
    let fake = RecordingNotifier::default();
    let s = Signup { notifier: &fake };
    s.register("bob");
    farewell(&fake, "bob");
    println!("  假实现记录到 {:?}", fake.sent.borrow());
}

// 让 &T 也实现 Notifier，这样 `Signup { notifier: &fake }` 能借用而不是移动假对象
impl<T: Notifier + ?Sized> Notifier for &T {
    fn notify(&self, to: &str, msg: &str) {
        (**self).notify(to, msg);
    }
}

fn main() {
    section_strategy_closure();
    section_strategy_trait();
    section_command();
    section_observer();
    section_observer_alt();
    section_di();
}
