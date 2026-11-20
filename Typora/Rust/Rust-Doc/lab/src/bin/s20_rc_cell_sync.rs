//! # s20_rc_cell_sync：Rc/Weak/RefCell/Cell/OnceCell/LazyCell + Arc/Mutex/RwLock/atomic/mpsc/scope/Condvar/thread_local
//!
//! 运行：`cargo run -p lab --bin s20_rc_cell_sync`
//! 观察：
//!   - 单线程共享：`Rc` + `RefCell`（运行时借用检查）、`Weak` 打破环、`Cell`（Copy 值的内部可变性）。
//!   - 一次性初始化：`OnceCell`/`LazyCell`（单线程）、`OnceLock`/`LazyLock`（线程安全、可放 static）。
//!   - 多线程：`Arc<Mutex<_>>`、`RwLock`、原子计数、`mpsc` 通道、`thread::scope` 借用栈数据、`Condvar`、`Barrier`。
//!   - `Mutex` 中毒（poison）与恢复；`thread_local!`。
//!   - 所有输出都做了确定性处理（排序、join 后再打印）。
//!
//! 试着改改：
//! 1. 把 `Arc<Mutex<i32>>` 换成 `Rc<RefCell<i32>>` 并 `thread::spawn`：E0277 `Rc<..>` cannot be sent between threads safely。
//! 2. 在第 1 节同时 `borrow_mut()` 两次（让两个 `RefMut` 同时存活）：运行时 panic `already borrowed: BorrowMutError`。
//! 3. 把 `fetch_add(1, Ordering::Relaxed)` 换成「先 load 再 store」的非原子写法，观察结果可能 < 总数（竞态）。
//! 4. 把 `thread::scope` 里的 `s.spawn(|| ...)` 换成 `thread::spawn(|| ...)`：E0373 closure may outlive the current function。
//! 5. 把第 9 节 Condvar 的 `while !*ready` 换成 `if !*ready`：理论上会遇到虚假唤醒（本例难复现，但这是规范写法）。

use std::cell::{Cell, LazyCell, OnceCell, RefCell};
use std::collections::HashMap;
use std::rc::{Rc, Weak};
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicUsize, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Barrier, Condvar, LazyLock, Mutex, OnceLock, RwLock};
use std::thread;
use std::time::Duration;

#[derive(Debug)]
struct Node {
    name: &'static str,
    parent: RefCell<Weak<Node>>,
    children: RefCell<Vec<Rc<Node>>>,
}

// CONFIG 要等运行期才知道值 → OnceLock（set 一次）；初始化函数在声明处就固定 → LazyLock（见下面的 TABLE）。
static CONFIG: OnceLock<String> = OnceLock::new();
static TABLE: LazyLock<HashMap<&'static str, u32>> = LazyLock::new(|| {
    println!("  （LazyLock 初始化函数运行了）");
    HashMap::from([("one", 1), ("two", 2)])
});
static HITS: AtomicUsize = AtomicUsize::new(0);

thread_local! {
    static DEPTH: Cell<u32> = const { Cell::new(0) };
    static LOG: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

fn main() {
    println!("== 1. Rc + RefCell：单线程共享可变 ==");
    let shared = Rc::new(RefCell::new(vec![1, 2, 3]));
    let other = Rc::clone(&shared);
    other.borrow_mut().push(4);
    println!(
        "shared = {:?}, strong_count = {}",
        shared.borrow(),
        Rc::strong_count(&shared)
    );
    {
        let _r1 = shared.borrow();
        let _r2 = shared.borrow(); // 多个不可变借用 OK
        println!(
            "同时持有两个 borrow()；try_borrow_mut 失败？{}",
            shared.try_borrow_mut().is_err()
        );
    }
    println!(
        "借用结束后 try_borrow_mut 成功？{}",
        shared.try_borrow_mut().is_ok()
    );
    drop(other);
    println!("drop 一个后 strong_count = {}", Rc::strong_count(&shared));
    let mut only = Rc::new(String::from("x"));
    Rc::get_mut(&mut only).unwrap().push('y'); // 唯一持有者才能拿到 &mut
    let two = Rc::clone(&only);
    println!("get_mut 在有第二个持有者时 = {:?}", Rc::get_mut(&mut only));
    let mut cow = Rc::clone(&two);
    Rc::make_mut(&mut cow).push('!'); // 写时复制：现在有多个持有者 → 克隆一份再改
    println!(
        "make_mut 之后：only = {only}, two = {two}, cow = {cow}；ptr_eq(only,two) = {}",
        Rc::ptr_eq(&only, &two)
    );
    println!("Rc::try_unwrap(cow) = {:?}", Rc::try_unwrap(cow));
    let rs: Rc<str> = Rc::from("共享字符串，无二次间接"); // Rc<str>：一次分配
    println!("Rc<str> = {rs}");

    println!("\n== 2. Weak：父子树，避免循环引用 ==");
    let leaf = Rc::new(Node {
        name: "leaf",
        parent: RefCell::new(Weak::new()),
        children: RefCell::new(vec![]),
    });
    println!(
        "leaf.parent.upgrade() = {:?}",
        leaf.parent.borrow().upgrade().map(|p| p.name)
    );
    {
        let branch = Rc::new(Node {
            name: "branch",
            parent: RefCell::new(Weak::new()),
            children: RefCell::new(vec![Rc::clone(&leaf)]),
        });
        *leaf.parent.borrow_mut() = Rc::downgrade(&branch);
        println!(
            "leaf.parent = {:?}",
            leaf.parent.borrow().upgrade().map(|p| p.name)
        );
        println!(
            "branch: strong = {}, weak = {}；leaf: strong = {}, weak = {}",
            Rc::strong_count(&branch),
            Rc::weak_count(&branch),
            Rc::strong_count(&leaf),
            Rc::weak_count(&leaf)
        );
        println!(
            "branch.children = {:?}",
            branch
                .children
                .borrow()
                .iter()
                .map(|c| c.name)
                .collect::<Vec<_>>()
        );
    }
    println!(
        "branch 出作用域后 leaf.parent.upgrade() = {:?}",
        leaf.parent.borrow().upgrade().map(|p| p.name)
    );
    let me = Rc::new_cyclic(|weak_self: &Weak<Node>| Node {
        name: "self-aware",
        parent: RefCell::new(weak_self.clone()),
        children: RefCell::new(vec![]),
    });
    println!(
        "new_cyclic：parent 指回自己？{}",
        Rc::ptr_eq(&me, &me.parent.borrow().upgrade().unwrap())
    );

    println!("\n== 3. Cell / OnceCell / LazyCell ==");
    let c = Cell::new(5);
    c.set(c.get() + 1); // 通过 &Cell 就能改：不返回引用，只整体存取
    let old = c.replace(100);
    println!(
        "Cell: old = {old}, now = {}, take = {}, after take = {}",
        c.get(),
        c.take(),
        c.get()
    );
    let oc: OnceCell<String> = OnceCell::new();
    println!("OnceCell 初始 = {:?}", oc.get());
    println!("get_or_init = {}", oc.get_or_init(|| "第一次".to_string()));
    println!(
        "再次 set = {:?}（已有值，返回 Err(新值)）",
        oc.set("第二次".to_string())
    );
    let lazy = LazyCell::new(|| {
        println!("  （LazyCell 初始化运行了）");
        6 * 7
    });
    println!("LazyCell 尚未访问");
    println!("LazyCell = {}；再访问 = {}", *lazy, *lazy);

    println!("\n== 4. static：OnceLock / LazyLock / AtomicUsize ==");
    println!("CONFIG.get() = {:?}", CONFIG.get());
    CONFIG.set("prod".to_string()).unwrap();
    println!(
        "set 之后 = {:?}；再 set = {:?}",
        CONFIG.get(),
        CONFIG.set("dev".into())
    );
    println!("TABLE 还没用到，下一行第一次访问：");
    println!("TABLE[\"two\"] = {}", TABLE["two"]);
    println!("TABLE[\"one\"] = {}（不再初始化）", TABLE["one"]);

    println!("\n== 5. Arc<Mutex>：多线程计数；join 之后再打印 ==");
    let counter = Arc::new(Mutex::new(0u32));
    let mut hs = Vec::new();
    for _ in 0..8 {
        let c = Arc::clone(&counter);
        hs.push(thread::spawn(move || {
            for _ in 0..1000 {
                *c.lock().unwrap() += 1; // 临时 guard，语句结束即解锁
            }
        }));
    }
    for h in hs {
        h.join().unwrap();
    }
    println!(
        "8 线程 × 1000 = {}，Arc strong_count = {}",
        *counter.lock().unwrap(),
        Arc::strong_count(&counter)
    );
    println!(
        "Arc::try_unwrap 取回 Mutex，再 into_inner = {:?}",
        Arc::try_unwrap(counter).unwrap().into_inner()
    );

    println!("\n== 6. 原子类型 + Ordering ==");
    let total = Arc::new(AtomicUsize::new(0));
    thread::scope(|s| {
        for i in 1..=4 {
            let total = Arc::clone(&total);
            s.spawn(move || {
                total.fetch_add(i * 10, Ordering::Relaxed); // 纯计数：Relaxed 够用
                HITS.fetch_add(1, Ordering::Relaxed);
            });
        }
    });
    println!(
        "total = {}，HITS = {}",
        total.load(Ordering::Relaxed),
        HITS.load(Ordering::Relaxed)
    );
    let a = AtomicI64::new(5);
    println!(
        "swap = {}, compare_exchange(6→7) = {:?}, compare_exchange(99→1) = {:?}",
        a.swap(6, Ordering::SeqCst),
        a.compare_exchange(6, 7, Ordering::SeqCst, Ordering::SeqCst),
        a.compare_exchange(99, 1, Ordering::SeqCst, Ordering::SeqCst)
    );
    println!(
        "fetch_update(×2) = {:?}，now = {}",
        a.fetch_update(Ordering::SeqCst, Ordering::SeqCst, |x| Some(x * 2)),
        a.load(Ordering::SeqCst)
    );
    println!(
        "fetch_max(100) 返回旧值 {}，fetch_sub(1) 返回 {}",
        a.fetch_max(100, Ordering::SeqCst),
        a.fetch_sub(1, Ordering::SeqCst)
    );
    // Release / Acquire：发布数据。写方先写数据再 Release 置标志；读方 Acquire 读到标志后保证看到数据
    let data = Arc::new(Mutex::new(0)); // 用 Mutex 仅为了在无 unsafe 下存「数据」；重点看 flag
    let flag = Arc::new(AtomicBool::new(false));
    let (d2, f2) = (Arc::clone(&data), Arc::clone(&flag));
    let producer = thread::spawn(move || {
        *d2.lock().unwrap() = 42;
        f2.store(true, Ordering::Release);
    });
    while !flag.load(Ordering::Acquire) {
        std::hint::spin_loop();
    }
    println!("Acquire 读到标志后看到的数据 = {}", *data.lock().unwrap());
    producer.join().unwrap();

    println!("\n== 7. mpsc 通道 ==");
    let (tx, rx) = mpsc::channel::<(usize, String)>();
    let workers: Vec<_> = (0..3)
        .map(|id| {
            let tx = tx.clone();
            thread::spawn(move || {
                tx.send((id, format!("来自工人 {id}"))).unwrap();
            })
        })
        .collect();
    drop(tx); // 丢掉原始发送端：否则 rx.iter() 永远等不到结束
    let mut got: Vec<_> = rx.iter().collect(); // 所有 Sender 都 drop 后迭代结束
    got.sort();
    println!("收到（排序后）= {:?}", got);
    for w in workers {
        w.join().unwrap();
    }
    let (tx, rx) = mpsc::channel::<i32>();
    println!("try_recv（空）= {:?}", rx.try_recv());
    println!(
        "recv_timeout(10ms) = {:?}",
        rx.recv_timeout(Duration::from_millis(10))
    );
    tx.send(1).unwrap();
    drop(tx);
    println!(
        "recv = {:?}；发送端全断后 recv = {:?}",
        rx.recv(),
        rx.recv()
    );
    let (stx, srx) = mpsc::sync_channel::<i32>(1); // 容量 1：第二次 send 会阻塞，try_send 立即返回
    stx.send(1).unwrap();
    println!(
        "sync_channel 满了 try_send = {:?}",
        stx.try_send(2).map_err(|e| e.to_string())
    );
    println!("接收 = {:?}", srx.recv());
    let (tx, rx) = mpsc::channel::<i32>();
    drop(rx);
    println!(
        "接收端没了：send = {:?}",
        tx.send(9).map_err(|e| e.to_string())
    );

    println!("\n== 8. thread::scope：借用栈上数据，无需 Arc / 'static ==");
    let mut nums = vec![1, 2, 3, 4, 5, 6];
    let (left, right) = nums.split_at_mut(3);
    thread::scope(|s| {
        s.spawn(|| left.iter_mut().for_each(|x| *x *= 10));
        let h = s.spawn(|| right.iter().sum::<i32>());
        println!("右半边的和（来自子线程返回值）= {}", h.join().unwrap());
    }); // 离开 scope 时自动 join 所有线程
    println!("nums = {:?}", nums);

    println!("\n== 9. RwLock / Condvar / Barrier ==");
    let rw = RwLock::new(vec![1]);
    {
        let r1 = rw.read().unwrap();
        let r2 = rw.read().unwrap(); // 多个读者
        println!(
            "两个读者同时：{:?} {:?}；try_write 失败？{}",
            *r1,
            *r2,
            rw.try_write().is_err()
        );
    }
    rw.write().unwrap().push(2);
    println!("写后 = {:?}", *rw.read().unwrap());
    let pair = Arc::new((Mutex::new(false), Condvar::new()));
    let pair2 = Arc::clone(&pair);
    let notifier = thread::spawn(move || {
        let (lock, cv) = &*pair2;
        *lock.lock().unwrap() = true;
        cv.notify_one();
    });
    {
        let (lock, cv) = &*pair;
        let mut ready = lock.lock().unwrap();
        while !*ready {
            // 循环：防虚假唤醒；wait 会原子地解锁并睡眠
            ready = cv.wait(ready).unwrap();
        }
        println!("Condvar 等到 ready = {}", *ready);
        // wait_while 更简洁：
        let _g = cv.wait_while(ready, |r| !*r).unwrap();
    }
    notifier.join().unwrap();
    let barrier = Arc::new(Barrier::new(3));
    let arrived = Arc::new(AtomicUsize::new(0));
    let hs: Vec<_> = (0..3)
        .map(|_| {
            let (b, a) = (Arc::clone(&barrier), Arc::clone(&arrived));
            thread::spawn(move || {
                a.fetch_add(1, Ordering::SeqCst);
                b.wait(); // 三个线程都到这里才继续
                a.load(Ordering::SeqCst) // 过了屏障，必然看到 3
            })
        })
        .collect();
    let seen: Vec<usize> = hs.into_iter().map(|h| h.join().unwrap()).collect();
    println!("过屏障后每个线程看到的到达数 = {:?}", seen);

    println!("\n== 10. Mutex 中毒 ==");
    let m = Arc::new(Mutex::new(1));
    let m2 = Arc::clone(&m);
    let r = thread::spawn(move || {
        let _g = m2.lock().unwrap();
        panic!("持锁时 panic（下面的 panic 信息来自这里，属预期）");
    })
    .join();
    println!(
        "子线程 join = Err? {}；is_poisoned = {}",
        r.is_err(),
        m.is_poisoned()
    );
    match m.lock() {
        Ok(_) => println!("没中毒"),
        Err(poisoned) => {
            let g = poisoned.into_inner(); // 仍可拿到数据
            println!("lock() 返回 Err(PoisonError)，into_inner 仍可访问：{}", *g);
        }
    }
    m.clear_poison();
    println!("clear_poison 后 lock().is_ok() = {}", m.lock().is_ok());

    println!("\n== 11. thread_local! 与线程基础 ==");
    DEPTH.with(|d| d.set(5));
    let other = thread::spawn(|| {
        DEPTH.with(|d| d.get()) // 每个线程独立一份，新线程看到初始值 0
    })
    .join()
    .unwrap();
    println!("主线程 DEPTH = {}，子线程 DEPTH = {}", DEPTH.get(), other); // LocalKey<Cell<T>>::get 便捷方法
    LOG.with_borrow_mut(|l| l.push("hello".into()));
    println!("LOG = {:?}", LOG.with_borrow(|l| l.clone()));
    let b = thread::Builder::new()
        .name("worker-A".into())
        .stack_size(256 * 1024);
    let name = b
        .spawn(|| thread::current().name().map(String::from))
        .unwrap()
        .join()
        .unwrap();
    println!(
        "Builder 命名线程 = {:?}；主线程名 = {:?}",
        name,
        thread::current().name()
    );
    println!(
        "available_parallelism > 0 ? {}",
        thread::available_parallelism()
            .map(|n| n.get() > 0)
            .unwrap_or(false)
    );
    let r = thread::spawn(|| -> i32 { panic!("演示线程 panic（输出属预期）") }).join();
    println!("线程 panic → join 返回 Err：{}", r.is_err());
    let parked = thread::spawn(|| {
        thread::park(); // 等 unpark
        "被唤醒"
    });
    thread::sleep(Duration::from_millis(10));
    parked.thread().unpark();
    println!("park/unpark：{}", parked.join().unwrap());
}
