//! # c15_cell_refcell：内部可变性：`Cell`、`RefCell`、`Ref::map`、mock 对象
//!
//! 运行：`cargo run -p lab --bin c15_cell_refcell`
//!
//! ## 观察什么
//! - `Cell<T>`：通过 `&self` 修改，办法是「整个值换进换出」（get/set/replace/take/swap），从不借出引用，所以没有运行时借用检查。
//! - `RefCell<T>`：能借出引用，借用规则（多个 `&` 或一个 `&mut`）推迟到**运行时**检查，违反就 panic。
//! - `try_borrow` / `try_borrow_mut` 返回 `Result`，不 panic。
//! - 用 `catch_unwind` 亲眼看 `already borrowed: BorrowMutError` / `already mutably borrowed: BorrowError`。
//! - `Ref::map` / `RefMut::map`：把借用「收窄」到某个字段。
//! - 官方的 mock 对象例子：`LimitTracker` + `MockMessenger`，用 `RefCell<Vec<String>>` 在 `&self` 的 `send` 里记录消息。
//! - 常见坑：持有 `Ref` 时调用了会 `borrow_mut` 的代码，要把借用限制在尽量小的作用域里。
//!
//! ## 试着改改
//! 1. 把步骤 3 里 `RefCell` 换成直接 `let v = vec![]` + `&v` 同时 `v.push()`，对比编译期报错 E0502 和运行时 panic 的差别。
//! 2. 对 `Cell<String>` 调用 `.get()` → E0599（`get` 只对 `T: Copy` 可用）；改用 `take()` 或 `replace()`。
//! 3. 在 `MockMessenger::send` 里写两次 `self.sent.borrow_mut()` 并同时存活（`let a = ...; let b = ...;`）→ 运行时 panic（编译器放行！）。
//! 4. 去掉 `RefCell`，把 `sent` 声明为 `Vec<String>` 并在 `&self` 的方法里 `push` → E0596（cannot borrow `self.sent` as mutable, as it is behind a `&` reference）。
//! 5. 试着把 `RefCell<i32>` 放进 `thread::spawn` 的闭包共享 → E0277（`RefCell` 不是 Sync）；多线程请用 `Mutex`。

use std::cell::{Cell, Ref, RefCell, RefMut};
use std::panic::{self, AssertUnwindSafe};

fn step(n: u32, title: &str) {
    println!("\n── [{n}] {title} ──");
}

// ────────── mock 对象例子（官方 15.5） ──────────
pub trait Messenger {
    fn send(&self, msg: &str); // 注意是 &self：外部不应要求可变
}

pub struct LimitTracker<'a, T: Messenger> {
    messenger: &'a T,
    value: usize,
    max: usize,
}

impl<'a, T: Messenger> LimitTracker<'a, T> {
    pub fn new(messenger: &'a T, max: usize) -> LimitTracker<'a, T> {
        LimitTracker {
            messenger,
            value: 0,
            max,
        }
    }

    pub fn set_value(&mut self, value: usize) {
        self.value = value;
        let percentage = self.value as f64 / self.max as f64;
        if percentage >= 1.0 {
            self.messenger.send("Error: You are over your quota!");
        } else if percentage >= 0.9 {
            self.messenger
                .send("Urgent warning: You've used up over 90% of your quota!");
        } else if percentage >= 0.75 {
            self.messenger
                .send("Warning: You've used up over 75% of your quota!");
        }
    }
}

struct MockMessenger {
    sent_messages: RefCell<Vec<String>>, // 内部可变性：send(&self) 里也能 push
}

impl MockMessenger {
    fn new() -> MockMessenger {
        MockMessenger {
            sent_messages: RefCell::new(vec![]),
        }
    }
}

impl Messenger for MockMessenger {
    fn send(&self, message: &str) {
        self.sent_messages.borrow_mut().push(String::from(message));
    }
}

// ────────── 用于 Ref::map ──────────
struct Inventory {
    name: String,
    items: Vec<String>,
}

struct Shop {
    inv: RefCell<Inventory>,
}

impl Shop {
    /// 只把 items 借出去，不暴露 name。返回 Ref<Vec<String>>，守卫仍在，借用状态仍被追踪。
    fn items(&self) -> Ref<'_, Vec<String>> {
        Ref::map(self.inv.borrow(), |inv| &inv.items)
    }
    fn items_mut(&self) -> RefMut<'_, Vec<String>> {
        RefMut::map(self.inv.borrow_mut(), |inv| &mut inv.items)
    }
}

/// 打印「把 panic 当结果」的辅助：屏蔽默认 panic 消息，只取出消息文本。
fn catch<F: FnOnce()>(f: F) -> Result<(), String> {
    let hook = panic::take_hook();
    panic::set_hook(Box::new(|_| {}));
    let r = panic::catch_unwind(AssertUnwindSafe(f));
    panic::set_hook(hook);
    r.map_err(|e| {
        if let Some(s) = e.downcast_ref::<String>() {
            s.clone()
        } else if let Some(s) = e.downcast_ref::<&str>() {
            s.to_string()
        } else {
            "未知 panic".to_string()
        }
    })
}

fn main() {
    step(1, "Cell<T>：get / set / replace / take / swap");
    let c = Cell::new(5);
    c.set(c.get() + 1); // 注意 c 不是 mut！只有 &self
    println!("    c.get() = {}", c.get());
    let old = c.replace(100);
    println!("    replace 返回旧值 {old}，现在 {}", c.get());
    let s = Cell::new(String::from("hello"));
    let taken = s.take(); // String 不是 Copy，不能 get，但可以 take（留下 Default）
    println!(
        "    String 用 take()：拿到 {taken:?}，Cell 里现在是 {:?}",
        s.take()
    );
    let a = Cell::new(1);
    let b = Cell::new(2);
    a.swap(&b);
    println!("    swap 之后 a = {}，b = {}", a.get(), b.get());
    // 经典用途：给 &self 方法加计数器、缓存标志位
    struct Counter {
        calls: Cell<u32>,
    }
    impl Counter {
        fn hit(&self) -> u32 {
            self.calls.set(self.calls.get() + 1);
            self.calls.get()
        }
    }
    let counter = Counter {
        calls: Cell::new(0),
    };
    counter.hit();
    counter.hit();
    println!("    Counter（&self 方法里计数）= {}", counter.hit());
    println!(
        "    size_of::<Cell<i32>>() = {}（和 i32 一样，没有额外开销）",
        std::mem::size_of::<Cell<i32>>()
    );
    println!(
        "    size_of::<RefCell<i32>>() = {}（多了借用计数）",
        std::mem::size_of::<RefCell<i32>>()
    );

    step(2, "RefCell<T>：borrow / borrow_mut / replace / take");
    let rc = RefCell::new(vec![1, 2, 3]);
    {
        let r1 = rc.borrow();
        let r2 = rc.borrow(); // 多个不可变借用没问题
        println!("    两个 borrow：{:?} {:?}，len = {}", *r1, *r2, r1.len());
    }
    rc.borrow_mut().push(4);
    println!("    push 后：{:?}", rc.borrow());
    let old = rc.replace(vec![9]); // 整个换掉，返回旧值
    println!("    replace 返回旧值 {old:?}，现在 {:?}", rc.borrow());
    let taken = rc.take();
    println!("    take 返回 {taken:?}，剩下 {:?}", rc.borrow());
    let v = rc.into_inner(); // 消耗 RefCell，拿回里面的值
    println!("    into_inner 拿回：{v:?}");

    step(3, "违反借用规则：编译通过，运行时 panic");
    let cell = RefCell::new(String::from("x"));
    let err1 = catch(|| {
        let _first = cell.borrow_mut();
        let _second = cell.borrow_mut(); // 第二个 &mut
    });
    println!("    两个 borrow_mut：{:?}", err1);
    let err2 = catch(|| {
        let _read = cell.borrow();
        let _write = cell.borrow_mut(); // 有读者时写
    });
    println!("    borrow 之后 borrow_mut：{:?}", err2);
    let err3 = catch(|| {
        let _write = cell.borrow_mut();
        let _read = cell.borrow(); // 有写者时读
    });
    println!("    borrow_mut 之后 borrow：{:?}", err3);
    println!("    （panic 消息在新版本里可能带位置信息；上面是 catch 到的文本）");

    step(4, "try_borrow / try_borrow_mut：不 panic，返回 Result");
    let guard = cell.borrow_mut();
    println!(
        "    持有 borrow_mut 时 try_borrow 是否 Err：{}",
        cell.try_borrow().is_err()
    );
    println!(
        "    持有 borrow_mut 时 try_borrow_mut 是否 Err：{}",
        cell.try_borrow_mut().is_err()
    );
    drop(guard);
    println!(
        "    释放后 try_borrow_mut 是否 Ok：{}",
        cell.try_borrow_mut().is_ok()
    );

    step(5, "Ref::map：只借出一部分");
    let shop = Shop {
        inv: RefCell::new(Inventory {
            name: "杂货铺".into(),
            items: vec!["苹果".into()],
        }),
    };
    shop.items_mut().push("梨".into());
    println!(
        "    店名 = {}，货物 = {:?}",
        shop.inv.borrow().name,
        *shop.items()
    );
    // 注意：只要 shop.items() 返回的 Ref 还活着，整个 inv 都处于「已借出」状态
    let held = shop.items();
    println!(
        "    持有 Ref 期间 try_borrow_mut 失败：{}",
        shop.inv.try_borrow_mut().is_err()
    );
    drop(held);

    step(6, "常见坑：借用守卫活得比想象的久");
    let queue = RefCell::new(vec![1, 2, 3]);
    // 错误写法（会 panic）：for 循环的迭代器借用了整个 Vec，循环体里又去 borrow_mut
    let bad = catch(|| {
        for x in queue.borrow().iter() {
            if *x == 2 {
                queue.borrow_mut().push(99); // 此时 borrow() 的 Ref 仍活着
            }
        }
    });
    println!("    遍历时修改：{bad:?}");
    // 正确写法：先把要处理的东西拿出来，缩短借用
    let snapshot: Vec<i32> = queue.borrow().clone();
    for x in snapshot {
        if x == 2 {
            queue.borrow_mut().push(99);
        }
    }
    println!("    先快照再修改：{:?}", queue.borrow());

    step(7, "官方例子：LimitTracker + MockMessenger");
    let mock = MockMessenger::new();
    let mut tracker = LimitTracker::new(&mock, 100);
    tracker.set_value(50); // 50%：不报
    tracker.set_value(80); // 80%：Warning
    tracker.set_value(95); // 95%：Urgent
    tracker.set_value(120); // 120%：Error
    let msgs = mock.sent_messages.borrow();
    println!("    收到 {} 条消息：", msgs.len());
    for (i, m) in msgs.iter().enumerate() {
        println!("      [{i}] {m}");
    }

    println!("\n全部完成");
}
