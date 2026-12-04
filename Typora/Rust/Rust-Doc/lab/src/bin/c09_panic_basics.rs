//! # c09_panic_basics —— panic!:什么会触发它、它怎么展开、怎么(极少数情况下)接住它
//!
//! 运行:`cargo run -p lab --bin c09_panic_basics`
//! 看回溯:`RUST_BACKTRACE=1 cargo run -p lab --bin c09_panic_basics -- backtrace`
//!
//! 对应官方:ch09-01 Unrecoverable Errors with panic!(含 Unwinding vs Abort)。
//! 对应文档:docs/ch09-error-handling.md 的「panic!」一节。
//!
//! ## 观察什么
//! - 常见的 panic 来源:显式 `panic!`、`unwrap()` on None、越界下标、除以零、整数溢出(debug)、`RefCell` 重复借用。
//! - panic 发生时栈被**展开**(unwinding):沿途的局部变量会被 drop(看 `Guard` 的输出)。
//! - 子线程 panic 不会拖垮主线程,`join()` 会返回 `Err`。
//! - `catch_unwind` 能接住 panic,但它不是 try/catch:不要拿它做普通错误处理。
//!
//! ## 试着改改
//! 1. 带参数 `backtrace` 运行,并设置 `RUST_BACKTRACE=1`,在输出里找到你自己的函数名。
//!    再试 `RUST_BACKTRACE=full`,比较多出来的内容。
//! 2. 在项目根的 `Cargo.toml` 里给 `[profile.dev]` 加 `panic = "abort"`(试完记得改回来),
//!    重新运行:`catch_unwind` 不再起作用,进程直接以 SIGABRT 退出,`Guard` 也不会 drop。
//! 3. 把 `step_overflow` 里的 `black_box` 去掉,让 `255u8 + 1` 变成编译期常量,
//!    看到的是编译错误(deny 级 lint `arithmetic_overflow`),而不是运行时 panic。
//! 4. 在 `step_unwind_drop` 里把 `Guard` 放进 `std::mem::forget`,观察它的 drop 不再被调用。

use std::cell::RefCell;
use std::hint::black_box;
use std::panic::{self, AssertUnwindSafe};
use std::thread;

/// 取出 panic 的消息(payload 通常是 &'static str 或 String)
fn payload_msg(p: &Box<dyn std::any::Any + Send>) -> String {
    if let Some(s) = p.downcast_ref::<&str>() {
        (*s).to_string()
    } else if let Some(s) = p.downcast_ref::<String>() {
        s.clone()
    } else {
        "<非字符串 payload>".to_string()
    }
}

fn main() {
    let want_backtrace = std::env::args().any(|a| a == "backtrace");

    if want_backtrace {
        // 保留默认钩子:RUST_BACKTRACE=1 时它会打印回溯
        println!("【回溯模式】panic 默认钩子会把消息(以及回溯)打到 stderr");
        let _ = panic::catch_unwind(inner_a);
        println!(
            "  提示:没有设置 RUST_BACKTRACE 时只会看到一行 note: run with `RUST_BACKTRACE=1`…"
        );
        return;
    }

    // 为了输出整洁,换成一行钩子;默认钩子的格式见 docs
    panic::set_hook(Box::new(|info| {
        let loc = info
            .location()
            .map(|l| format!("{}:{}", l.file(), l.line()));
        println!("   [钩子] 消息={:?} 位置={:?}", info.payload_as_str(), loc);
    }));

    step_sources();
    step_overflow();
    step_unwind_drop();
    step_thread();
    step_catch_unwind();
    step_custom_payload();
}

fn inner_a() {
    inner_b();
}
fn inner_b() {
    let v: Vec<i32> = vec![1, 2, 3];
    let i = black_box(99);
    println!("  即将越界访问 v[{i}]");
    let _ = v[i];
}

fn try_it(label: &str, f: impl FnOnce()) {
    let r = panic::catch_unwind(AssertUnwindSafe(f));
    match r {
        Ok(()) => println!("  {label}: 没有 panic"),
        Err(p) => println!("  {label}: panic 了 => {}", payload_msg(&p)),
    }
}

fn step_sources() {
    println!("【步骤 1】常见的 panic 来源");
    try_it("panic!(\"...\")", || panic!("我主动 panic 的,编号 {}", 42));
    try_it("None.unwrap()", || {
        let x: Option<i32> = black_box(None);
        x.unwrap();
    });
    try_it("Err.expect(\"msg\")", || {
        let r: Result<i32, String> = black_box(Err("磁盘满了".into()));
        r.expect("写入日志必须成功");
    });
    try_it("v[99] 越界", || {
        let v = [1, 2, 3];
        let _ = v[black_box(99)];
    });
    try_it("除以零", || {
        let d = black_box(0);
        let _ = 10 / d;
    });
    try_it("RefCell 重复可变借用", || {
        let c = RefCell::new(1);
        let _a = c.borrow_mut();
        let _b = c.borrow_mut(); // 运行时借用检查失败
    });
    try_it("str 切片不在字符边界", || {
        let s = "你好";
        let _ = &s[black_box(0)..black_box(1)];
    });
    try_it("unreachable!()", || {
        unreachable!("走到这里说明逻辑 bug");
    });
}

fn step_overflow() {
    println!("【步骤 2】整数溢出:debug 构建 panic,release 构建回绕(wrap)");
    try_it("u8 255 + 1", || {
        let a: u8 = black_box(255);
        let _ = a + 1; // debug: panic "attempt to add with overflow"
    });
    // 不想 panic,明确选择语义:
    let a: u8 = black_box(255);
    println!("  wrapping_add = {}", a.wrapping_add(1));
    println!("  checked_add  = {:?}", a.checked_add(1));
    println!("  saturating_add = {}", a.saturating_add(1));
    println!("  overflowing_add = {:?}", a.overflowing_add(1));
    println!("  (debug 构建默认开启溢出检查;release 默认关闭。可用 overflow-checks 配置改变)");
}

struct Guard(&'static str);
impl Drop for Guard {
    fn drop(&mut self) {
        println!(
            "    Guard({}) 被 drop —— 展开过程中,栈上的值会被清理",
            self.0
        );
    }
}

fn step_unwind_drop() {
    println!("【步骤 3】展开(unwinding)会逐层 drop 局部变量");
    fn level2() {
        let _g = Guard("level2");
        panic!("在 level2 炸了");
    }
    fn level1() {
        let _g = Guard("level1");
        level2();
        println!("    这行不会执行");
    }
    let _outer = Guard("outer(在 try_it 之外)");
    try_it("level1 -> level2", level1);
    println!("  catch 之后程序继续运行;outer 还活着");
}

fn step_thread() {
    println!("【步骤 4】子线程 panic:主线程不受影响,join 得到 Err");
    let h = thread::spawn(|| {
        let _g = Guard("子线程局部");
        panic!("子线程出错");
    });
    match h.join() {
        Ok(()) => println!("  子线程正常结束"),
        Err(p) => println!("  join => Err({:?})", payload_msg(&p)),
    }
    println!("  主线程继续");
}

fn step_catch_unwind() {
    println!("【步骤 5】catch_unwind:边界处的保险,不是 try/catch");
    // 合理用途:FFI 边界(unwinding 穿过 C 栈是未定义行为)、线程池/服务器不让一个任务带崩全局
    let r = panic::catch_unwind(|| {
        let v: Vec<u32> = Vec::new();
        v.iter().sum::<u32>() / v.len() as u32 // 0 / 0 的整数除法 → panic
    });
    println!("  catch_unwind 结果 is_err={}", r.is_err());
    // 注意:捕获要求闭包 UnwindSafe;有 &mut 捕获时要 AssertUnwindSafe 你自己担保状态没被弄坏
    let mut counter = 0;
    let r = panic::catch_unwind(AssertUnwindSafe(|| {
        counter += 1;
        if counter == 1 {
            panic!("第一次就炸");
        }
    }));
    println!(
        "  counter={counter} is_err={}(panic 前的修改是保留的 —— 状态可能不一致)",
        r.is_err()
    );
    // 如果需要,可以重新抛出
    if let Err(p) = r {
        let r2 = panic::catch_unwind(AssertUnwindSafe(|| panic::resume_unwind(p)));
        println!(
            "  resume_unwind 重新抛出后再次被接住: is_err={}",
            r2.is_err()
        );
    }
}

fn step_custom_payload() {
    println!("【步骤 6】panic_any:payload 可以是任意类型(极少用)");
    #[derive(Debug)]
    struct MyPanic {
        code: i32,
    }
    // 注意:闭包以 panic 结尾,返回类型会被推成 `!`,所以要显式标注 Result<(), _>,否则 if let Err 会被判为"必然匹配"
    let r: Result<(), Box<dyn std::any::Any + Send>> = panic::catch_unwind(|| {
        panic::panic_any(MyPanic { code: 7 });
    });
    if let Err(p) = r {
        match p.downcast::<MyPanic>() {
            Ok(m) => println!("  拿到自定义 payload: {m:?},code={}", m.code),
            Err(_) => println!("  不是 MyPanic"),
        }
    }
}
