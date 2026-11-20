//! # c15_rc_refcell_graph：`Rc<RefCell<T>>`：多个所有者都能修改同一份数据
//!
//! 运行：`cargo run -p lab --bin c15_rc_refcell_graph`
//!
//! ## 观察什么
//! - `Rc<RefCell<T>>` = 「共享所有权」+「运行时检查的可变性」，是单线程里共享可变状态的标准组合。
//! - 官方的例子：`Rc<RefCell<i32>>` 做成列表的节点值，改一处，所有共享者都看到。
//! - 观察者模式：主题（Subject）只存 `Weak`，观察者被销毁后自动失效，不会泄漏、也不会悬空。
//! - 共享的有向无环图（DAG）：多个节点指向同一个下游节点，修改下游，所有上游都能看到。
//! - 重入陷阱：在回调里再次借用同一个 `RefCell`，运行时 `try_borrow_mut` 失败。
//! - 这个组合的「坏味道」：见本程序最后一步对比 ID + 集中存储的写法（详见 `c15_tree_arena`）。
//!
//! ## 试着改改
//! 1. 把步骤 1 的 `Rc<RefCell<i32>>` 改成 `Rc<i32>` 再 `*shared += 1` → 编译错误 E0594（cannot assign to data in an `Rc`）。
//! 2. 步骤 3：让观察者回调里再调用 `subject.borrow_mut().subscribe(...)`，观察 `already borrowed` 的 panic（或改用 `try_borrow_mut`）。
//! 3. 给 `Node` 加一条回到上游的强引用（`Rc`）制造环，用步骤 2 的计数打印验证泄漏；然后改成 `Weak` 修复。
//! 4. 想想：把 `Rc` 换成 `Arc`、`RefCell` 换成 `Mutex`，就是多线程版本（`Arc<Mutex<T>>`，见 ch16）。

use std::cell::RefCell;
use std::rc::{Rc, Weak};

fn step(n: u32, title: &str) {
    println!("\n── [{n}] {title} ──");
}

// ───────────── 官方例子：Rc<RefCell<i32>> ─────────────
#[derive(Debug)]
#[allow(dead_code)] // 同上：字段只通过 Debug 输出被读取
enum List {
    Cons(Rc<RefCell<i32>>, Rc<List>),
    Nil,
}
use List::{Cons, Nil};

// ───────────── 观察者模式 ─────────────
trait Observer {
    fn notify(&mut self, event: &str);
    fn name(&self) -> String;
}

struct Logger {
    id: u32,
    seen: Vec<String>,
}
impl Observer for Logger {
    fn notify(&mut self, event: &str) {
        self.seen.push(event.to_string());
        println!("      Logger#{} 收到：{event}", self.id);
    }
    fn name(&self) -> String {
        format!("Logger#{}", self.id)
    }
}

struct Counter {
    count: u32,
}
impl Observer for Counter {
    fn notify(&mut self, _event: &str) {
        self.count += 1;
    }
    fn name(&self) -> String {
        "Counter".into()
    }
}

#[derive(Default)]
struct Subject {
    // 只存 Weak：主题不拥有观察者，观察者的生命周期由外部决定
    observers: Vec<Weak<RefCell<dyn Observer>>>,
}

impl Subject {
    fn subscribe(&mut self, o: &Rc<RefCell<dyn Observer>>) {
        self.observers.push(Rc::downgrade(o));
    }

    fn publish(&mut self, event: &str) {
        // 顺手清理已经失效的观察者
        self.observers.retain(|w| w.strong_count() > 0);
        for w in &self.observers {
            if let Some(o) = w.upgrade() {
                o.borrow_mut().notify(event);
            }
        }
    }

    fn alive(&self) -> usize {
        self.observers
            .iter()
            .filter(|w| w.strong_count() > 0)
            .count()
    }
}

// ───────────── 共享 DAG ─────────────
struct Node {
    name: &'static str,
    value: i32,
    children: Vec<Rc<RefCell<Node>>>,
}

impl Node {
    fn new(name: &'static str, value: i32) -> Rc<RefCell<Node>> {
        Rc::new(RefCell::new(Node {
            name,
            value,
            children: vec![],
        }))
    }
}

/// 递归求和：钻石形状里共享的节点会被访问多次，所以结果会重复计数（这里故意保留以说明「共享」）
fn sum(node: &Rc<RefCell<Node>>) -> i32 {
    let n = node.borrow();
    n.value + n.children.iter().map(sum).sum::<i32>()
}

fn main() {
    step(1, "官方例子：多个列表共享并修改同一个值");
    let value = Rc::new(RefCell::new(5));
    let a = Rc::new(Cons(Rc::clone(&value), Rc::new(Nil)));
    let b = Cons(Rc::new(RefCell::new(3)), Rc::clone(&a));
    let c = Cons(Rc::new(RefCell::new(4)), Rc::clone(&a));
    *value.borrow_mut() += 10; // 自动解引用：value 是 Rc<RefCell<i32>>，borrow_mut() 来自 RefCell
    println!("    a after = {a:?}");
    println!("    b after = {b:?}");
    println!("    c after = {c:?}");
    println!(
        "    value 的强引用数 = {}（value 自己 + a 里那个）",
        Rc::strong_count(&value)
    );

    step(2, "观察者模式：Subject 只存 Weak");
    let mut subject = Subject::default();
    let logger: Rc<RefCell<dyn Observer>> = Rc::new(RefCell::new(Logger {
        id: 1,
        seen: vec![],
    }));
    let counter = Rc::new(RefCell::new(Counter { count: 0 }));
    let counter_dyn: Rc<RefCell<dyn Observer>> = counter.clone(); // 同一份数据，多了个 dyn 视图
    subject.subscribe(&logger);
    subject.subscribe(&counter_dyn);
    println!(
        "    订阅了 {} 个观察者（强引用数 logger={}，counter={}）",
        subject.alive(),
        Rc::strong_count(&logger),
        Rc::strong_count(&counter)
    );
    println!("    发布 \"启动\"：");
    subject.publish("启动");
    println!("    发布 \"运行中\"：");
    subject.publish("运行中");
    println!("    Counter 记到的事件数 = {}", counter.borrow().count);

    println!("    现在让 logger 销毁……");
    drop(logger); // 最后一个强引用没了，Subject 里的 Weak 自动失效
    println!("    还活着的观察者：{}", subject.alive());
    println!("    再发布 \"收尾\"（Logger 已经不会收到）：");
    subject.publish("收尾");
    println!("    Counter 记到的事件数 = {}", counter.borrow().count);
    println!(
        "    Counter 的名字（通过 dyn 视图）= {}",
        counter_dyn.borrow().name()
    );

    step(3, "共享 DAG：两个上游节点共享同一个下游");
    let leaf = Node::new("leaf", 1);
    let left = Node::new("left", 10);
    let right = Node::new("right", 100);
    left.borrow_mut().children.push(Rc::clone(&leaf));
    right.borrow_mut().children.push(Rc::clone(&leaf));
    let root = Node::new("root", 1000);
    root.borrow_mut().children.push(Rc::clone(&left));
    root.borrow_mut().children.push(Rc::clone(&right));
    println!(
        "    leaf 的强引用数 = {}（leaf 变量 + left + right）",
        Rc::strong_count(&leaf)
    );
    println!("    sum(root) = {}（leaf 被走了两遍）", sum(&root));
    leaf.borrow_mut().value = 5; // 改一处，两条路径都看到
    println!("    把 leaf 改成 5：sum(root) = {}", sum(&root));
    println!(
        "    节点名字：{} → {} / {}",
        root.borrow().name,
        left.borrow().name,
        right.borrow().name
    );

    step(4, "重入陷阱：在持有借用时再次借用");
    let shared = Rc::new(RefCell::new(vec![1, 2, 3]));
    let guard = shared.borrow_mut();
    // 假设这里调用了某个回调，回调内部又想修改 shared……
    match shared.try_borrow_mut() {
        Ok(_) => println!("    （不会到这里）"),
        Err(e) => println!("    回调里 try_borrow_mut 失败：{e}（真用 borrow_mut 就会 panic）"),
    }
    drop(guard);

    step(5, "这个组合的味道：能不能换成「ID + 集中存储」？");
    println!(
        "    Rc<RefCell<Node>> 的代价：每个节点 2 个计数 + 借用标志，运行时才发现借用冲突，容易有环。"
    );
    println!(
        "    如果结构是树/图且节点全部由一个所有者管理，用 Vec<Node> + usize 下标更简单（见 c15_tree_arena）。"
    );
    println!(
        "    如果只是想「回调里改外部状态」，通常传 &mut 参数或用消息通道，比共享可变状态更清晰。"
    );

    println!("\n全部完成");
}
