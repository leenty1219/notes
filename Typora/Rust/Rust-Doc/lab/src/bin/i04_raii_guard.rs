//! # i04_raii_guard：RAII 与 Drop 守卫
//!
//! 运行：`cargo run -p lab --bin i04_raii_guard`
//!
//! 观察输出：
//! - 第 1 节：`Drop` 的触发顺序：局部变量按声明的"逆序"销毁，结构体字段按声明的"正序"销毁；
//! - 第 2 节：`Defer` 守卫（类似 Go 的 `defer` / Swift 的 `defer {}`）：离开作用域时无论正常返回还是 `?` 提前返回都会执行；
//! - 第 3 节：类 `MutexGuard` 的守卫：构造时"加锁"、析构时"解锁"，持有期间借用原数据；
//! - 第 4 节：`mem::forget` 会跳过 `Drop`（泄漏是安全的）；`ManuallyDrop` 手动控制；
//! - 第 5 节：`Option::take()` —— 在 `drop(&mut self)` 里取出需要"按值消耗"的字段；
//! - 第 6 节：panic 时仍会 unwind 并执行 Drop（用 `catch_unwind` 观察）。
//!
//! ## 试着改改
//! 1. 在第 1 节把 `let _a = Noisy("a");` 改成 `let _ = Noisy("a");`
//!    → 输出变化：`_` 模式不绑定变量，值立刻被销毁，"drop a" 跑到了整个第 1 节输出的最前面，
//!    作用域末尾也不再有它。这是最常见的 RAII 坑（守卫必须绑定到一个名字，哪怕是 `_guard`）。
//! 2. 把 `drop(early);` 改成 `early.drop();`
//!    → 编译错误 E0040（explicit use of destructor method），编译器建议改用 `drop(early)`。
//! 3. 给 `Noisy` 加 `#[derive(Clone, Copy)]`
//!    → 编译错误 E0184（the trait `Copy` cannot be implemented for this type; the type has a destructor）。
//! 4. 把 `Resource::drop` 里的 `if let Some(c) = self.conn.take() {` 改成 `if let Some(c) = self.conn {`
//!    → 编译错误 E0507（cannot move out of `self.conn` as enum variant `Some` which is behind a mutable reference）。

use std::cell::RefCell;
use std::mem::{self, ManuallyDrop};
use std::ops::{Deref, DerefMut};
use std::panic::{self, AssertUnwindSafe};

// ============ 1. 基础：谁先销毁？ ============
struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("    drop {}", self.0);
    }
}

#[allow(dead_code)] // 字段存在只是为了观察它们的 drop 顺序，从不被读取
struct Pair {
    first: Noisy,
    second: Noisy,
}

// 结构体自己的 Drop 先跑，然后字段按声明顺序（first → second）销毁
impl Drop for Pair {
    fn drop(&mut self) {
        println!("    drop Pair（自身的 Drop 先于字段）");
    }
}

// ============ 2. Defer 守卫 ============
// 泛型 + 闭包；Option 是为了在 drop 里能"按值"取出 FnOnce 并调用
struct Defer<F: FnOnce()>(Option<F>);

impl<F: FnOnce()> Drop for Defer<F> {
    fn drop(&mut self) {
        if let Some(f) = self.0.take() {
            f();
        }
    }
}

fn defer<F: FnOnce()>(f: F) -> Defer<F> {
    Defer(Some(f))
}

fn work(fail_early: bool) -> Result<u32, String> {
    let _cleanup = defer(|| println!("    [defer] 清理资源"));
    println!("    开始工作");
    if fail_early {
        return Err("提前失败".into()); // 提前返回，守卫依然会触发
    }
    println!("    工作完成");
    Ok(42)
}

// ============ 3. MutexGuard 风格的守卫 ============
// 模拟一个"锁"：用 RefCell<Vec<String>> 记录加锁/解锁日志
struct Lock<T> {
    data: T,
    log: RefCell<Vec<String>>,
}

struct Guard<'a, T> {
    lock: &'a mut Lock<T>,
}

impl<T> Lock<T> {
    fn new(data: T) -> Self {
        Lock {
            data,
            log: RefCell::new(Vec::new()),
        }
    }

    fn lock(&mut self) -> Guard<'_, T> {
        self.log.borrow_mut().push("lock".into());
        Guard { lock: self }
    }
}

// Deref / DerefMut：像用 &T / &mut T 一样用 guard
impl<T> Deref for Guard<'_, T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.lock.data
    }
}
impl<T> DerefMut for Guard<'_, T> {
    fn deref_mut(&mut self) -> &mut T {
        &mut self.lock.data
    }
}
impl<T> Drop for Guard<'_, T> {
    fn drop(&mut self) {
        self.lock.log.borrow_mut().push("unlock".into());
    }
}

// ============ 5. Drop 里需要按值消耗的字段 ============
struct Conn(&'static str);

impl Conn {
    // 按值消耗 self：关闭后不能再用
    fn close(self) {
        println!("    Conn::close({})（按值消耗）", self.0);
    }
}

struct Resource {
    conn: Option<Conn>,
}

impl Drop for Resource {
    fn drop(&mut self) {
        // drop 只拿到 &mut self，不能 move 出字段；Option::take() 把它换成 None 再取走
        if let Some(c) = self.conn.take() {
            c.close();
        }
    }
}

fn main() {
    println!("== 1. Drop 顺序 ==");
    {
        let _a = Noisy("a");
        let _b = Noisy("b");
        let _pair = Pair {
            first: Noisy("pair.first"),
            second: Noisy("pair.second"),
        };
        println!("    作用域末尾（局部变量逆序：pair → b → a）");
    }
    println!("  -- 对比：`let _ = ...` 立刻销毁 --");
    let _ = Noisy("立刻销毁");
    println!("    上一行的 drop 已经发生");
    println!("  -- 显式 drop() 提前销毁 --");
    let early = Noisy("early");
    drop(early);
    println!("    drop(early) 之后");

    println!("\n== 2. Defer 守卫 ==");
    println!("  work(false) = {:?}", work(false));
    println!("  work(true)  = {:?}", work(true));

    println!("\n== 3. MutexGuard 风格 ==");
    let mut lock = Lock::new(vec![1, 2, 3]);
    {
        let mut g = lock.lock();
        g.push(4); // 通过 DerefMut 直接调 Vec 的方法
        println!("    持有锁时 len = {}", g.len());
    } // g 在这里 drop → "unlock"
    println!("    日志 = {:?}", lock.log.borrow());
    println!("    数据 = {:?}", lock.data);

    println!("\n== 4. mem::forget 与 ManuallyDrop ==");
    let leaked = Noisy("被 forget 的值");
    mem::forget(leaked); // 不会打印 drop：泄漏在 Rust 里是"安全"的，只是浪费
    println!("    forget 之后，没有 drop 输出");
    let mut md = ManuallyDrop::new(Noisy("ManuallyDrop 手动销毁"));
    println!("    离开作用域前手动 drop 一次");
    // SAFETY: md 之后不再使用，且只 drop 一次
    unsafe { ManuallyDrop::drop(&mut md) };

    println!("\n== 5. Option::take() in Drop ==");
    {
        let _r = Resource {
            conn: Some(Conn("db")),
        };
        println!("    Resource 即将离开作用域");
    }

    println!("\n== 6. panic 时 unwind 也会 Drop ==");
    // 静默默认 panic 输出，保持演示输出整洁
    panic::set_hook(Box::new(|_| {}));
    let result = panic::catch_unwind(AssertUnwindSafe(|| {
        let _g = Noisy("panic 前创建的值");
        panic!("boom");
    }));
    let _ = panic::take_hook();
    println!("    catch_unwind 结果 is_err = {}", result.is_err());
}
