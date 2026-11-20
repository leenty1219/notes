//! # c16_mutex_basic：Mutex<T> 的单线程 API
//!
//! 运行：`cargo run -p lab --bin c16_mutex_basic`
//!
//! 对应文档：`docs/ch16-concurrency.md` →「16.3 共享状态并发 / Mutex<T> 的 API」
//!
//! ## 观察什么
//! - `Mutex<T>` 把数据**装在锁里面**：不拿到锁，就根本碰不到 `T`（C/Java 里锁和数据是分开的，容易忘加锁）。
//! - `lock()` 返回 `LockResult<MutexGuard<T>>`；`MutexGuard` 实现了 `Deref/DerefMut`，用起来像 `&mut T`。
//! - 守卫（guard）离开作用域就自动解锁（RAII）。**没有 unlock() 方法**，想提前解锁就缩小作用域或 `drop(guard)`。
//! - `Mutex::new` 是 `const fn`：可以直接放进 `static`，不再需要 lazy_static。
//! - `try_lock`、`get_mut`、`into_inner` 的用途。
//!
//! ## 试着改改
//! 1. 步骤 3：把 `drop(guard)` 删掉，之后的 `m.lock()` 会在同一线程死锁（卡住）或 panic（行为未定义，标准库文档明确这么说）。
//! 2. 步骤 1：去掉 `let m = Mutex::new(5)` 里的 `mut`——本来就没有 mut，能改值正是「内部可变性」；再试 `let m = RefCell::new(5)` 对比。
//! 3. 步骤 2：把 `*guard += 1` 改成 `*guard = "字符串"` → 编译错误 E0308（类型不匹配）。
//! 4. 步骤 5：在持有 `get_mut` 返回的引用时再用 `m.lock()` → 编译错误 E0502（`get_mut` 需要 `&mut Mutex`，与共享借用冲突）。
//! 5. 步骤 4：试着把 guard 存进结构体字段再 move 到另一个线程 → 编译错误 E0277（`MutexGuard` 不是 `Send`）。

use std::sync::{Mutex, TryLockError};

fn step(n: u32, title: &str) {
    println!("\n── [{n}] {title} ──");
}

/// 全局锁：Mutex::new 是 const fn，可以直接做 static，不需要 lazy_static / once_cell
static GLOBAL_LOG: Mutex<Vec<String>> = Mutex::new(Vec::new());

fn log(msg: &str) {
    GLOBAL_LOG.lock().unwrap().push(msg.to_string());
}

fn main() {
    step(1, "lock() 拿到守卫，像 &mut T 一样使用");
    let m = Mutex::new(5); // 注意：不是 `let mut m`——通过 &Mutex 就能修改内部数据
    {
        let mut guard = m.lock().unwrap(); // MutexGuard<i32>
        *guard = 6; // DerefMut：解引用后赋值
        println!("  锁里面现在是 {}", *guard);
    } // ← guard 在这里 drop，自动解锁
    println!("  离开作用域后 m = {m:?}");

    step(2, "临时守卫：一条语句里拿锁、用完即还");
    *m.lock().unwrap() += 10; // 守卫是临时值，语句结束时 drop
    println!("  += 10 之后: {}", m.lock().unwrap());
    let len_like = m.lock().unwrap().to_string().len(); // 链式调用也一样，分号处解锁
    println!("  字符串长度 = {len_like}");

    step(3, "守卫存活期间，锁一直被占着");
    let guard = m.lock().unwrap();
    println!("  持锁时 Debug 显示: {m:?}");
    // 同一线程再次 lock()：标准库文档说「可能死锁也可能 panic」，所以这里用 try_lock 安全地探测
    match m.try_lock() {
        Ok(_) => println!("  try_lock 成功（不应该发生）"),
        Err(TryLockError::WouldBlock) => println!("  try_lock => WouldBlock：锁被占着"),
        Err(TryLockError::Poisoned(_)) => println!("  try_lock => Poisoned"),
    }
    drop(guard); // 提前释放：没有 unlock()，用 drop
    println!(
        "  drop(guard) 之后 try_lock 是否成功: {}",
        m.try_lock().is_ok()
    );

    step(4, "Mutex<Vec<T>>：共享的可变集合");
    let list = Mutex::new(vec![1, 2, 3]);
    list.lock().unwrap().push(4);
    {
        let mut g = list.lock().unwrap();
        g.retain(|x| x % 2 == 0);
        g.push(100);
    }
    println!("  list = {:?}", list.lock().unwrap());

    step(5, "get_mut / into_inner：不需要锁的场合");
    let mut m2 = Mutex::new(String::from("独占"));
    // 有 &mut Mutex（独占所有权）→ 编译器已经保证没有别人，不用真的加锁
    m2.get_mut().unwrap().push_str("访问");
    println!("  get_mut 修改后: {:?}", m2.get_mut().unwrap());
    // into_inner 消费掉 Mutex，拿回里面的 T
    let s: String = m2.into_inner().unwrap();
    println!("  into_inner 取回: {s:?}");

    step(6, "static Mutex：全局共享日志");
    log("第一条");
    log("第二条");
    println!("  全局日志 = {:?}", GLOBAL_LOG.lock().unwrap());

    step(7, "Mutex 的 Debug 输出");
    let m3 = Mutex::new(42);
    println!("  空闲:   {m3:?}");
    let _g = m3.lock().unwrap();
    println!("  被锁住: {m3:?}（不会为了打印而去拿锁，所以不会死锁）");
}
