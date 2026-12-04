//! 内部可变性 (interior mutability) 全家福: Cell / RefCell / OnceCell / LazyCell /
//! OnceLock / LazyLock / Mutex / RwLock / Atomic，以及 Rc+Weak、锁作用域与中毒。
//!
//! 运行: `cargo run -p lab --bin i14_interior_mutability`
//!
//! 观察输出:
//! - `== 1 ==` Cell: 通过 `&self` 修改计数器; `Cell<Option<T>>` + `take()`。
//! - `== 2 ==` RefCell: 运行时借用检查，`try_borrow_mut` 返回 Err 而不是 panic。
//! - `== 3 ==` 一次性初始化: OnceCell / LazyCell / OnceLock / LazyLock，看初始化闭包只跑一次。
//! - `== 4 ==` 记忆化 (memoization): `&self` 方法里写缓存，注意不要把借用跨过递归调用。
//! - `== 5 ==` `Rc` + `Weak` 父指针: 强/弱计数的变化; 强引用环为什么泄漏 (Drop 不会被调用)。
//! - `== 6 ==` 共享计数的三种写法: `Arc<Mutex<_>>` / channel / Atomic。
//! - `== 7 ==` `RwLock`: 多读单写。
//! - `== 8 ==` 锁中毒 (poisoning) 与恢复; 缩小锁的作用域; `match m.lock()` 的临时量陷阱。
//!
//! 试着改改:
//! 1. 在 `section_refcell` 里把 `match cell.try_borrow_mut() {..}` 换成 `cell.borrow_mut().push(9);`:
//!    编译通过，运行时 panic `RefCell already borrowed` (编译期不报错! 这就是 RefCell 的代价)。
//! 2. 在 `Counter` 里把 `Cell<u32>` 换成 `u32`，`hit(&self)` 里写 `self.n += 1`:
//!    E0594 `cannot assign to `self.n`, which is behind a `&` reference`。
//! 3. 在 `section_threads` 把第一段的 `Arc` 换成 `Rc` (含 `Rc::new`、`Rc::clone`):
//!    E0277 ``Rc<Mutex<u32>>` cannot be sent between threads safely`。
//! 4. 在 `Fib::get` 里把 `if let Some(&v) = self.cache.borrow().get(&n) {..}` 换成
//!    `let _held = self.cache.borrow_mut();`(守卫活过递归): 运行时 panic `RefCell already borrowed`。
//! 5. 在 `section_weak` 的强环部分，给 `a`、`b` 之间只保留 `a -> b` 一条边 (删掉 `b.children..push` 那行):
//!    不再泄漏，会看到 `drop cycle-a` / `drop cycle-b`，新增 Drop 次数变成 2。

use std::cell::{Cell, LazyCell, OnceCell, RefCell};
use std::collections::HashMap;
use std::rc::{Rc, Weak};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, LazyLock, Mutex, OnceLock, RwLock, mpsc};
use std::thread;

// ---------------------------------------------------------------------------
// 1. Cell
// ---------------------------------------------------------------------------

struct Counter {
    n: Cell<u32>,
    last_error: Cell<Option<&'static str>>,
}

impl Counter {
    fn new() -> Self {
        Counter {
            n: Cell::new(0),
            last_error: Cell::new(None),
        }
    }
    // &self 就能改: 对外 API 看起来是"只读"，内部可变
    fn hit(&self) -> u32 {
        self.n.set(self.n.get() + 1);
        self.n.get()
    }
    fn fail(&self, why: &'static str) {
        self.last_error.set(Some(why));
    }
    // Cell<Option<T>>::take(): 取走并留下 None，一次性消费的经典写法
    fn take_error(&self) -> Option<&'static str> {
        self.last_error.take()
    }
}

fn section_cell() {
    println!("== 1. Cell: 值进值出，从不借出引用 ==");
    let c = Counter::new();
    c.hit();
    c.hit();
    println!("  hit 三次 => {}", c.hit());
    c.fail("disk full");
    println!("  take_error = {:?}", c.take_error());
    println!("  再 take    = {:?}", c.take_error());
    let x = Cell::new(10);
    let old = x.replace(20);
    println!("  replace: old={old} new={}", x.get());
    println!(
        "  Cell::take 取走并留下 Default: {} 之后是 {}",
        x.take(),
        x.get()
    );
}

// ---------------------------------------------------------------------------
// 2. RefCell
// ---------------------------------------------------------------------------

fn section_refcell() {
    println!("\n== 2. RefCell: 运行时检查借用规则 ==");
    let cell = RefCell::new(vec![1, 2, 3]);
    {
        let r1 = cell.borrow();
        let r2 = cell.borrow(); // 多个共享借用 OK
        println!("  两个 borrow 同时存在: {} {}", r1.len(), r2.len());
        match cell.try_borrow_mut() {
            Ok(_) => println!("  不可能"),
            Err(e) => println!("  try_borrow_mut 失败: {e} / {e:?}"),
        }
    } // r1 r2 在此 drop
    cell.borrow_mut().push(4);
    println!("  push 之后 = {:?}", cell.borrow());
    // Ref::map: 借出内部的一部分
    let first = std::cell::Ref::map(cell.borrow(), |v| &v[0]);
    println!("  Ref::map 借出第一个元素 = {}", *first);
}

// ---------------------------------------------------------------------------
// 3. 一次性初始化
// ---------------------------------------------------------------------------

static INIT_COUNT: AtomicUsize = AtomicUsize::new(0);

fn expensive(label: &str) -> String {
    INIT_COUNT.fetch_add(1, Ordering::SeqCst);
    println!("    (初始化 {label} 运行了)");
    format!("value-of-{label}")
}

static CONFIG: LazyLock<String> = LazyLock::new(|| expensive("LazyLock CONFIG"));
static ONCE: OnceLock<u32> = OnceLock::new();

struct Service {
    // 懒计算的字段: 第一次用到时才算
    banner: OnceCell<String>,
}

impl Service {
    fn banner(&self) -> &str {
        self.banner.get_or_init(|| expensive("OnceCell banner"))
    }
}

fn section_once() {
    println!("\n== 3. OnceCell / LazyCell / OnceLock / LazyLock ==");
    let svc = Service {
        banner: OnceCell::new(),
    };
    println!("  第 1 次 banner = {}", svc.banner());
    println!("  第 2 次 banner = {} (不再初始化)", svc.banner());

    let lazy = LazyCell::new(|| expensive("LazyCell"));
    println!("  LazyCell 创建后还没初始化");
    println!("  首次解引用 = {}", *lazy);
    println!("  再次解引用 = {}", *lazy);

    println!("  静态 LazyLock: 首次访问前没有初始化");
    println!("  CONFIG = {}", *CONFIG);
    println!("  CONFIG = {}", *CONFIG);

    println!("  OnceLock::set 第一次 = {:?}", ONCE.set(7));
    println!("  OnceLock::set 第二次 = {:?} (值被还回来)", ONCE.set(8));
    println!("  OnceLock::get = {:?}", ONCE.get());
    println!("  初始化总次数 = {}", INIT_COUNT.load(Ordering::SeqCst));
}

// ---------------------------------------------------------------------------
// 4. 记忆化
// ---------------------------------------------------------------------------

struct Fib {
    cache: RefCell<HashMap<u64, u64>>,
    calls: Cell<u32>,
}

impl Fib {
    fn get(&self, n: u64) -> u64 {
        self.calls.set(self.calls.get() + 1);
        if n < 2 {
            return n;
        }
        // 关键: 这一行的 Ref 是临时量，语句结束就释放，所以后面的递归可以再借。
        if let Some(&v) = self.cache.borrow().get(&n) {
            return v;
        }
        // 错误写法: `let cache = self.cache.borrow_mut();` 然后递归 => 递归里 borrow() panic。
        let v = self.get(n - 1) + self.get(n - 2);
        self.cache.borrow_mut().insert(n, v);
        v
    }
}

fn section_memo() {
    println!("\n== 4. 记忆化: &self + RefCell<HashMap> ==");
    let f = Fib {
        cache: RefCell::new(HashMap::new()),
        calls: Cell::new(0),
    };
    println!("  fib(50) = {}, 调用次数 = {}", f.get(50), f.calls.get());
    println!(
        "  再调一次 fib(50) = {}, 累计调用次数 = {}",
        f.get(50),
        f.calls.get()
    );
}

// ---------------------------------------------------------------------------
// 5. Rc + Weak
// ---------------------------------------------------------------------------

static DROPS: AtomicUsize = AtomicUsize::new(0);

struct TreeNode {
    name: &'static str,
    parent: RefCell<Weak<TreeNode>>,
    children: RefCell<Vec<Rc<TreeNode>>>,
}

impl Drop for TreeNode {
    fn drop(&mut self) {
        DROPS.fetch_add(1, Ordering::SeqCst);
        println!("    drop {}", self.name);
    }
}

fn node(name: &'static str) -> Rc<TreeNode> {
    Rc::new(TreeNode {
        name,
        parent: RefCell::new(Weak::new()),
        children: RefCell::new(vec![]),
    })
}

fn section_weak() {
    println!("\n== 5. Rc + Weak: 父指针不增加强计数 ==");
    let leaf = node("leaf");
    println!(
        "  leaf: strong={} weak={}",
        Rc::strong_count(&leaf),
        Rc::weak_count(&leaf)
    );
    {
        let branch = node("branch");
        branch.children.borrow_mut().push(Rc::clone(&leaf));
        *leaf.parent.borrow_mut() = Rc::downgrade(&branch);
        println!(
            "  挂上后: leaf strong={} (自己+branch.children), branch strong={} weak={}",
            Rc::strong_count(&leaf),
            Rc::strong_count(&branch),
            Rc::weak_count(&branch)
        );
        println!(
            "  leaf.parent = {:?}",
            leaf.parent.borrow().upgrade().map(|p| p.name)
        );
    } // branch 在这里 drop: 强计数 1 -> 0 (leaf 的 parent 只是弱引用)
    println!(
        "  branch 离开作用域后 leaf.parent = {:?}",
        leaf.parent.borrow().upgrade().map(|p| p.name)
    );
    println!("  leaf strong={} (只剩自己)", Rc::strong_count(&leaf));
    drop(leaf);

    println!("  -- 强引用环 --");
    let before = DROPS.load(Ordering::SeqCst);
    {
        let a = node("cycle-a");
        let b = node("cycle-b");
        a.children.borrow_mut().push(Rc::clone(&b));
        // 故意造环: b 的 children 里放回 a (强引用)
        b.children.borrow_mut().push(Rc::clone(&a));
        println!(
            "  a strong={} b strong={}",
            Rc::strong_count(&a),
            Rc::strong_count(&b)
        );
    } // a, b 离开作用域，各自强计数 2 -> 1，永远到不了 0
    println!(
        "  强环之后新增的 Drop 次数 = {} (泄漏: 没有任何 `drop cycle-*` 输出)",
        DROPS.load(Ordering::SeqCst) - before
    );
}

// ---------------------------------------------------------------------------
// 6. 共享计数的三种写法
// ---------------------------------------------------------------------------

fn section_threads() {
    println!("\n== 6. Arc<Mutex> vs channel vs Atomic ==");
    const THREADS: u32 = 4;
    const PER: u32 = 1000;

    // (a) 共享状态: Arc<Mutex<_>>
    let c = Arc::new(Mutex::new(0u32));
    let hs: Vec<_> = (0..THREADS)
        .map(|_| {
            let c = Arc::clone(&c);
            thread::spawn(move || {
                for _ in 0..PER {
                    *c.lock().unwrap() += 1;
                }
            })
        })
        .collect();
    for h in hs {
        h.join().unwrap();
    }
    println!("  Arc<Mutex<u32>> = {}", *c.lock().unwrap());

    // (b) 消息传递: 每个线程只发"我数了多少"，由一个所有者汇总。没有锁。
    let (tx, rx) = mpsc::channel();
    let hs: Vec<_> = (0..THREADS)
        .map(|_| {
            let tx = tx.clone();
            thread::spawn(move || tx.send(PER).unwrap())
        })
        .collect();
    drop(tx); // 丢掉原始发送端，否则 rx 迭代永不结束
    for h in hs {
        h.join().unwrap();
    }
    println!("  channel 汇总    = {}", rx.iter().sum::<u32>());

    // (c) 单个整数计数器: 原子类型比 Mutex<u32> 更合适
    let a = Arc::new(AtomicUsize::new(0));
    let hs: Vec<_> = (0..THREADS)
        .map(|_| {
            let a = Arc::clone(&a);
            thread::spawn(move || {
                for _ in 0..PER {
                    a.fetch_add(1, Ordering::Relaxed);
                }
            })
        })
        .collect();
    for h in hs {
        h.join().unwrap();
    }
    println!("  AtomicUsize     = {}", a.load(Ordering::Relaxed));
}

// ---------------------------------------------------------------------------
// 7. RwLock
// ---------------------------------------------------------------------------

fn section_rwlock() {
    println!("\n== 7. RwLock: 多读单写 ==");
    let cfg = RwLock::new(String::from("v1"));
    {
        let r1 = cfg.read().unwrap();
        let r2 = cfg.read().unwrap();
        println!("  两个读者同时存在: {} {}", *r1, *r2);
        println!("  有读者时 try_write 是否成功: {}", cfg.try_write().is_ok());
    }
    cfg.write().unwrap().push_str("-patched");
    println!("  写入后 = {}", cfg.read().unwrap());
}

// ---------------------------------------------------------------------------
// 8. 中毒、锁作用域
// ---------------------------------------------------------------------------

fn section_lock_scope() {
    println!("\n== 8. 中毒与锁作用域 ==");
    let m = Arc::new(Mutex::new(vec![1, 2, 3]));

    // 让持锁线程 panic。先把默认的 panic 提示静音，免得 stderr 嘈杂。
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let m2 = Arc::clone(&m);
    let r = thread::spawn(move || {
        let mut g = m2.lock().unwrap();
        g.push(4);
        panic!("worker died while holding the lock");
    })
    .join();
    std::panic::set_hook(default_hook);
    println!("  子线程 join 结果 is_err = {}", r.is_err());
    println!("  m.is_poisoned() = {}", m.is_poisoned());
    match m.lock() {
        Ok(_) => println!("  不可能"),
        Err(poisoned) => {
            // 数据仍然可以拿到: 由你决定是否信任中途停下的状态
            let data = poisoned.into_inner();
            println!("  PoisonError::into_inner 取回数据 = {:?}", *data);
        }
    }
    m.clear_poison();
    println!("  clear_poison 之后 is_poisoned = {}", m.is_poisoned());

    // 缩小锁的作用域: 在锁内只做最少的事 (取副本)，慢活放到锁外。
    let snapshot: Vec<i32> = {
        let guard = m.lock().unwrap_or_else(|e| e.into_inner());
        guard.clone()
    }; // guard 在块尾释放
    println!("  锁外处理副本: sum = {}", snapshot.iter().sum::<i32>());

    // 手动 drop 提前释放
    let guard = m.lock().unwrap_or_else(|e| e.into_inner());
    let n = guard.len();
    drop(guard);
    println!(
        "  drop(guard) 之后可以再次 lock: try_lock ok = {}",
        m.try_lock().is_ok()
    );
    println!("  (n = {n})");

    // 陷阱: match 的 scrutinee 里的临时 MutexGuard 活到整个 match 结束
    let held = match m.lock().unwrap_or_else(|e| e.into_inner()).first() {
        Some(_) => m.try_lock().is_err(), // 守卫仍活着 => try_lock 失败
        None => false,
    };
    println!("  match 臂内锁仍被持有 (try_lock 失败) = {held}");
    // 修法: 先把需要的值取出来，再 match
    let first = m.lock().unwrap_or_else(|e| e.into_inner()).first().copied();
    let held = match first {
        Some(_) => m.try_lock().is_err(),
        None => false,
    };
    println!("  先取值再 match 之后 (锁已释放) try_lock 失败 = {held}");
}

fn main() {
    section_cell();
    section_refcell();
    section_once();
    section_memo();
    section_weak();
    section_threads();
    section_rwlock();
    section_lock_scope();
}
