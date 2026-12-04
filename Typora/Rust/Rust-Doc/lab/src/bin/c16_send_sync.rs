//! # c16_send_sync：Send 与 Sync——谁能跨线程，谁不能
//!
//! 运行：`cargo run -p lab --bin c16_send_sync`
//!
//! 对应文档：`docs/ch16-concurrency.md` →「16.4 用 Send 和 Sync 扩展并发」
//!
//! ## 观察什么
//! - `T: Send`：值可以被**移动**到另一个线程（所有权转移）。
//! - `T: Sync`：`&T` 可以被**共享**给另一个线程。等价说法：`T: Sync` ⇔ `&T: Send`。
//! - 它们是「自动 trait」（auto trait）+ 标记 trait：由字段自动推导，没有方法。
//! - 步骤 1 打印了一张真实的类型表（用编译期探测技巧得到，不是手写的）。
//! - 想让包含裸指针的类型跨线程，只能 `unsafe impl Send/Sync`，并自己对「线程安全」负责（步骤 3）。
//! - 注意 2021+ 闭包的「不相交字段捕获」会绕过你给包装类型加的 `unsafe impl Send`（步骤 3 的坑）。
//!
//! ## 试着改改
//! 1. 步骤 4：把 `Mutex<Cell<i32>>` 换成 `Cell<i32>` 并用 `Arc` 共享 → 编译错误 E0277（`Cell<i32>` cannot be shared between threads safely）。
//! 2. 步骤 3：去掉 `unsafe impl Send for SendPtr {}` → 编译错误 E0277（`*mut u32` cannot be sent between threads safely）。
//! 3. 步骤 2：给 `Plain` 结构体加一个 `Rc<i32>` 字段，表格里它的 Send/Sync 立刻变成 ✗。
//! 4. 步骤 3：把写入下标改成两个线程都写同一个下标——编译器不会拦你：`unsafe impl` 就是你承诺「我保证没有竞争」。

use std::cell::{Cell, RefCell};
use std::marker::PhantomData;
use std::rc::Rc;
use std::sync::mpsc::{Receiver, Sender};
use std::sync::{Arc, Mutex, MutexGuard, RwLock};
use std::thread;

fn step(n: u32, title: &str) {
    println!("\n── [{n}] {title} ──");
}

// ───────────── 编译期探测：某类型是不是 Send / Sync ─────────────
// 技巧：给「探针类型」同时提供一个 trait 里的默认常量(false)和一个带约束的固有常量(true)。
// 固有常量在约束满足时优先被选中，否则退回 trait 里的 false。只对「具体类型」有效，对泛型参数无效。
trait NotSend {
    const IS_SEND: bool = false;
}
impl<T: ?Sized> NotSend for T {}
struct ProbeSend<T: ?Sized>(PhantomData<T>);
impl<T: ?Sized + Send> ProbeSend<T> {
    const IS_SEND: bool = true;
}

trait NotSync {
    const IS_SYNC: bool = false;
}
impl<T: ?Sized> NotSync for T {}
struct ProbeSync<T: ?Sized>(PhantomData<T>);
impl<T: ?Sized + Sync> ProbeSync<T> {
    const IS_SYNC: bool = true;
}

fn mark(b: bool) -> &'static str {
    if b { "✓" } else { "✗" }
}

macro_rules! row {
    ($t:ty, $why:expr) => {
        println!(
            "  {:<30} Send {}  Sync {}   {}",
            stringify!($t),
            mark(ProbeSend::<$t>::IS_SEND),
            mark(ProbeSync::<$t>::IS_SYNC),
            $why
        )
    };
}

// ───────────── 编译期断言：约束写在函数签名里，不满足就编译不过 ─────────────
fn assert_send<T: Send>() {}
fn assert_sync<T: Sync>() {}

// ───────────── 自定义类型：由字段自动推导 ─────────────
#[allow(dead_code)] // 字段只是为了让编译器推导 Send/Sync，并不读取
struct Plain {
    id: u32,
    name: String,
}

#[allow(dead_code)]
struct HasRc {
    shared: Rc<i32>,
}

/// 用 PhantomData<*const ()> 给类型打上「!Send + !Sync」的标记，而不改变它的大小
#[allow(dead_code)]
struct MainThreadOnly {
    id: u32,
    _not_send: PhantomData<*const ()>,
}

// ───────────── 步骤 3：包装裸指针并手动 impl Send / Sync ─────────────
/// 指向一段 u32 缓冲区的裸指针。裸指针默认既不 Send 也不 Sync。
#[derive(Clone, Copy)]
struct SendPtr(*mut u32);

// SAFETY: 本程序保证——
//   1. 指针指向的 Vec 在所有使用它的线程结束之前一直存活（thread::scope 保证）；
//   2. 不同线程只写入互不重叠的下标，没有任何两个线程访问同一个元素；
//   3. 写入期间没有任何其他代码持有这个 Vec 的引用。
// 因此跨线程传递这个指针不会产生数据竞争。编译器无法验证这三点，所以必须 unsafe。
unsafe impl Send for SendPtr {}
unsafe impl Sync for SendPtr {}

impl SendPtr {
    /// 通过「方法」访问内部指针：闭包里写 `ptr.write_at(..)` 会捕获整个 `ptr`（SendPtr: Send）。
    /// 如果写成 `ptr.0.add(i)`，edition 2021+ 的闭包只会捕获字段 `ptr.0`（裸指针），而它不是 Send！
    ///
    /// # Safety
    /// 调用者必须保证 `i` 在缓冲区范围内，且没有其他线程同时访问下标 `i`。
    unsafe fn write_at(&self, i: usize, v: u32) {
        unsafe { *self.0.add(i) = v };
    }
}

fn main() {
    step(1, "常见类型的 Send / Sync 一览表（编译期探测的真实结果）");
    println!("  ── 两者皆有（放心用）");
    row!(i32, "基本类型");
    row!(String, "拥有所有权的普通数据");
    row!(Vec<i32>, "容器随元素而定");
    row!(&'static str, "共享引用：T: Sync 则 &T: Send");
    row!(Arc<i32>, "Arc<T>: Send+Sync ⇔ T: Send+Sync");
    row!(Mutex<i32>, "Mutex<T>: Sync ⇔ T: Send（锁让「读写」互斥）");
    row!(RwLock<Vec<i32>>, "RwLock<T>: Sync ⇔ T: Send+Sync");
    row!(Arc<Mutex<Vec<i32>>>, "最常见的共享可变状态");
    row!(std::sync::atomic::AtomicUsize, "原子类型");
    row!(Sender<i32>, "自 Rust 1.72 起 Sender 也是 Sync");
    println!("  ── Send 但不是 Sync（可以搬走，不能共享引用）");
    row!(Cell<i32>, "无同步的内部可变性");
    row!(RefCell<i32>, "运行时借用计数不是线程安全的");
    row!(Receiver<i32>, "single consumer：不能多线程同时 recv");
    println!("  ── 不是 Send 但是 Sync（极少见）");
    row!(MutexGuard<'static, i32>, "有些系统要求「谁加锁谁解锁」");
    println!("  ── 两者皆无（只能待在一个线程里）");
    row!(Rc<i32>, "引用计数不是原子的");
    row!(*const i32, "裸指针：编译器什么都不保证");
    row!(*mut i32, "同上");
    row!(Arc<Cell<i32>>, "Arc<T> 要求 T: Sync，Cell 不满足");
    row!(Arc<RefCell<i32>>, "同上");
    row!(Box<dyn Fn()>, "dyn 默认不带 Send/Sync");
    row!(Box<dyn Fn() + Send>, "加上 Send 就可以（但还不是 Sync）");
    row!(Box<dyn Fn() + Send + Sync>, "两个都加");
    row!(std::rc::Weak<i32>, "Rc 的弱引用同样不行");
    row!(std::sync::Weak<i32>, "Arc 的弱引用可以");

    step(2, "自定义类型：由字段自动推导");
    row!(Plain, "字段全是 Send+Sync → 自动 Send+Sync");
    row!(HasRc, "只要有一个字段是 Rc → 整体 !Send !Sync");
    row!(
        MainThreadOnly,
        "PhantomData<*const ()> 零成本地「传染」出 !Send !Sync"
    );
    println!("  对应的编译期断言写法（不满足会编译失败，这里都通过了）：");
    assert_send::<Plain>();
    assert_sync::<Plain>();
    assert_send::<Arc<Mutex<i32>>>();
    assert_sync::<Arc<Mutex<i32>>>();
    println!(
        "    assert_send::<Plain>() / assert_sync::<Plain>() / assert_send::<Arc<Mutex<i32>>>() ✓"
    );

    step(3, "unsafe impl Send/Sync：自己对线程安全负责");
    let mut buffer = vec![0u32; 12];
    let ptr = SendPtr(buffer.as_mut_ptr());
    let len = buffer.len();
    thread::scope(|s| {
        for t in 0..3usize {
            s.spawn(move || {
                // 每个线程只写自己负责的 4 个下标：t*4 .. t*4+4（互不重叠）
                for i in (t * 4)..(t * 4 + 4) {
                    assert!(i < len);
                    // SAFETY: i < len（上面断言），且不同线程的下标区间不相交；buffer 在 scope 结束前一直存活。
                    unsafe { ptr.write_at(i, (t * 100 + i) as u32) };
                }
            });
        }
    });
    println!("  三个线程通过裸指针各写一段: {buffer:?}");
    row!(SendPtr, "手动 unsafe impl 之后");

    step(4, "把 !Sync 的东西用 Mutex 包起来，就能共享了");
    // Cell<i32> 是 !Sync，Arc<Cell<i32>> 根本过不了编译。
    // 但 Mutex<T>: Sync 只要求 T: Send，而 Cell<i32> 是 Send——所以 Arc<Mutex<Cell<i32>>> 完全合法
    let shared = Arc::new(Mutex::new(Cell::new(0)));
    let hs: Vec<_> = (0..4)
        .map(|_| {
            let shared = Arc::clone(&shared);
            thread::spawn(move || {
                let g = shared.lock().unwrap();
                g.set(g.get() + 1);
            })
        })
        .collect();
    for h in hs {
        h.join().unwrap();
    }
    println!(
        "  4 个线程通过 Mutex<Cell<i32>> 累加: {}",
        shared.lock().unwrap().get()
    );
    row!(Mutex<Cell<i32>>, "Mutex 把「非 Sync」变成「Sync」");

    step(5, "thread::spawn 的签名里，Send 和 'static 各管什么");
    println!("  pub fn spawn<F, T>(f: F) -> JoinHandle<T>");
    println!("  where F: FnOnce() -> T + Send + 'static, T: Send + 'static");
    println!("  Send     : 闭包（连同它捕获的所有值）要能被搬到新线程；返回值也要能搬回来");
    println!("  'static  : 闭包不能借用调用者栈上的数据（线程可能比调用者活得久）");
    println!("  二者无关：&'static i32 满足 'static；Rc<i32> 满足 'static，却不是 Send。");
    println!("  thread::scope 里 spawn 去掉了 'static 要求（线程保证先结束），但仍然要求 Send。");
}
