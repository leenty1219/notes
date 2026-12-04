//! # c13_callbacks：回调 / 事件处理器模式（`Vec<Box<dyn FnMut>>`）
//!
//! 运行：`cargo run -p lab --bin c13_callbacks`
//!
//! 观察：
//! - 步骤 1：最小的事件总线 `EventBus`：注册多个回调，触发时依次调用。
//! - 步骤 2：回调能带状态（`FnMut`）：计数器、累加器；以及用 `Rc<RefCell<..>>` 在回调之间/回调与外界共享状态。
//! - 步骤 3：一次性回调 `Box<dyn FnOnce>`：任务队列 / 延迟执行；`Vec<Box<dyn FnOnce>>` 的消耗方式。
//! - 步骤 4：带 id 的注册/注销（返回 token），防止回调泄漏。
//! - 步骤 5：回调的生命周期：借用局部变量的回调要带 `'a`，不带则默认 `'static`。
//!
//! ## 试着改改
//! 1. 步骤 2：把 `Rc<RefCell<Vec<String>>>` 换成直接捕获 `&mut Vec<String>` 并注册进 `Box<dyn FnMut(&str)>`：
//!    E0597 / E0373 / “borrowed value does not live long enough”（`Box<dyn FnMut>` 默认 `'static`）。
//! 2. 步骤 3：对已调用过的 `FnOnce` 回调再调用一次：E0382。
//! 3. 步骤 3：把 `Vec<Box<dyn FnOnce()>>` 换成 `Vec<Box<dyn Fn()>>` 并在里面移出捕获的 `String`：E0507。
//! 4. 步骤 4：注销时用错 token 类型（比如传 `usize`），观察 E0308。

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

// ---------------------------------------------------------------------------
// 步骤 1：最小事件总线
// ---------------------------------------------------------------------------

/// 回调类型别名：避免到处写 `Box<dyn FnMut(&str)>`（clippy::type_complexity 也会提醒）。
type Handler = Box<dyn FnMut(&str)>;

struct EventBus {
    // FnMut：回调可以修改自己捕获的状态；Box<dyn ..>：把不同闭包装进同一个 Vec。
    handlers: Vec<Handler>,
}

impl EventBus {
    fn new() -> Self {
        EventBus {
            handlers: Vec::new(),
        }
    }

    /// `impl FnMut(&str) + 'static`：泛型参数接收具体闭包，再装箱。
    /// `'static` 表示闭包里不能含有短命的借用（要么 move 进来，要么是 'static 引用）。
    fn on(&mut self, handler: impl FnMut(&str) + 'static) {
        self.handlers.push(Box::new(handler));
    }

    fn emit(&mut self, event: &str) {
        for h in &mut self.handlers {
            h(event); // 调用 Box<dyn FnMut>：直接 h(..) 即可
        }
    }
}

fn step1_event_bus() {
    println!("== 步骤 1: 最小事件总线 ==");
    let mut bus = EventBus::new();
    bus.on(|e| println!("  处理器 A 收到: {e}"));
    bus.on(|e| println!("  处理器 B 收到(大写): {}", e.to_uppercase()));
    bus.emit("click");
    bus.emit("keypress");
}

// ---------------------------------------------------------------------------
// 步骤 2：带状态的回调 + 共享状态
// ---------------------------------------------------------------------------

fn step2_stateful_handlers() {
    println!("\n== 步骤 2: 回调带状态 / 共享状态 ==");
    let mut bus = EventBus::new();

    // 回调自己拥有一个计数器：move 进去之后外面看不见。
    let mut count = 0;
    bus.on(move |_| {
        count += 1;
        println!("  计数回调：这是第 {count} 次事件");
    });

    // 想让外界也能读到回调收集的结果：Rc<RefCell<..>> 共享所有权 + 内部可变性（详见 ch15）。
    let log: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let log_for_handler = Rc::clone(&log);
    bus.on(move |e| log_for_handler.borrow_mut().push(e.to_string()));

    bus.emit("open");
    bus.emit("save");
    bus.emit("close");

    println!("  外面读取共享日志: {:?}", log.borrow());
    println!(
        "  Rc 强引用计数 = {}（log + 回调内部各一份）",
        Rc::strong_count(&log)
    );
}

// ---------------------------------------------------------------------------
// 步骤 3：一次性回调（FnOnce）
// ---------------------------------------------------------------------------

struct TaskQueue {
    tasks: Vec<Box<dyn FnOnce() -> String>>,
}

impl TaskQueue {
    fn new() -> Self {
        TaskQueue { tasks: Vec::new() }
    }

    fn push(&mut self, task: impl FnOnce() -> String + 'static) {
        self.tasks.push(Box::new(task));
    }

    /// 把整个 Vec 消耗掉：`into_iter` 拿到 `Box<dyn FnOnce>` 的所有权才能调用。
    /// `Box<dyn FnOnce()>` 能直接调用（自 Rust 1.35 起）。
    fn run_all(self) -> Vec<String> {
        self.tasks.into_iter().map(|t| t()).collect()
    }
}

fn step3_fn_once_queue() {
    println!("\n== 步骤 3: Box<dyn FnOnce> 任务队列 ==");
    let mut q = TaskQueue::new();

    let report = String::from("季度报告");
    q.push(move || format!("发送 {report}（所有权被任务吃掉）"));
    q.push(|| "清理缓存".to_string());
    let id = 7;
    q.push(move || format!("处理订单 #{id}"));

    for line in q.run_all() {
        println!("  结果: {line}");
    }
}

// ---------------------------------------------------------------------------
// 步骤 4：注册 / 注销
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
struct Token(u32);

struct Registry {
    next_id: u32,
    handlers: HashMap<Token, Box<dyn Fn(i32) -> i32>>,
}

impl Registry {
    fn new() -> Self {
        Registry {
            next_id: 0,
            handlers: HashMap::new(),
        }
    }

    fn register(&mut self, h: impl Fn(i32) -> i32 + 'static) -> Token {
        let t = Token(self.next_id);
        self.next_id += 1;
        self.handlers.insert(t, Box::new(h));
        t
    }

    fn unregister(&mut self, t: Token) -> bool {
        self.handlers.remove(&t).is_some()
    }

    /// 依次把值交给所有处理器；HashMap 的遍历顺序不固定，所以先按 token 排序保证输出稳定。
    fn dispatch(&self, x: i32) -> Vec<(Token, i32)> {
        let mut keys: Vec<_> = self.handlers.keys().copied().collect();
        keys.sort_by_key(|t| t.0);
        keys.into_iter()
            .map(|t| (t, (self.handlers[&t])(x)))
            .collect()
    }
}

fn step4_register_unregister() {
    println!("\n== 步骤 4: 带 token 的注册/注销 ==");
    let mut reg = Registry::new();
    let a = reg.register(|x| x + 1);
    let b = reg.register(|x| x * 10);
    let c = reg.register(move |x| x - 100);
    println!("  dispatch(5) = {:?}", reg.dispatch(5));
    println!("  注销 {b:?}: {}", reg.unregister(b));
    println!("  再注销一次 {b:?}: {}", reg.unregister(b));
    println!("  dispatch(5) = {:?}", reg.dispatch(5));
    let _ = (a, c);
}

// ---------------------------------------------------------------------------
// 步骤 5：回调的生命周期
// ---------------------------------------------------------------------------

/// 当回调需要借用局部变量时，容器类型要带生命周期参数 `'a`，
/// 并把 trait 对象写成 `Box<dyn FnMut(i32) + 'a>`。
struct ScopedBus<'a> {
    handlers: Vec<Box<dyn FnMut(i32) + 'a>>,
}

impl<'a> ScopedBus<'a> {
    fn on(&mut self, h: impl FnMut(i32) + 'a) {
        self.handlers.push(Box::new(h));
    }
    fn emit(&mut self, x: i32) {
        for h in &mut self.handlers {
            h(x);
        }
    }
}

fn step5_lifetimes() {
    println!("\n== 步骤 5: 借用局部变量的回调需要 'a ==");
    let mut sum = 0;
    let mut max = i32::MIN;
    {
        let mut bus = ScopedBus {
            handlers: Vec::new(),
        };
        bus.on(|x| sum += x); // 可变借用 sum
        bus.on(|x| max = max.max(x)); // 可变借用 max（不同变量，不冲突）
        for x in [3, 9, 4] {
            bus.emit(x);
        }
    } // bus 在这里 drop，借用结束，外面才能再读 sum/max
    println!("  sum = {sum}, max = {max}");
}

fn main() {
    step1_event_bus();
    step2_stateful_handlers();
    step3_fn_once_queue();
    step4_register_unregister();
    step5_lifetimes();
}
