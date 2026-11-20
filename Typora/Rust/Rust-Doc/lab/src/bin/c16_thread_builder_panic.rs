//! # c16_thread_builder_panic：thread::Builder、线程名、panic 与 join 的 Err
//!
//! 运行：`cargo run -p lab --bin c16_thread_builder_panic`
//!
//! 对应文档：`docs/ch16-concurrency.md` →「JoinHandle 的结果与 panic」「thread::Builder」
//!
//! ## 观察什么
//! - `thread::Builder::new().name(..).stack_size(..).spawn(..)` 可以给线程起名、指定栈大小，
//!   并且返回 `io::Result<JoinHandle<T>>`（系统创建线程失败时是 `Err`，而不是直接 panic）。
//! - 线程里 panic 不会让进程退出；`join()` 会返回 `Err(Box<dyn Any + Send>)`。
//! - panic 的 payload 要 `downcast_ref::<&str>()` 或 `downcast_ref::<String>()` 才能读出消息：
//!   `panic!("字面量")` 是 `&'static str`，`panic!("带 {格式}")` 是 `String`。
//! - 线程 panic 时栈会「展开」（unwind），栈上的值照常 `drop`。
//! - 默认的 panic 提示（`thread '...' panicked at ...`）是打到 **stderr** 的，stdout 的内容保持稳定。
//!
//! ## 试着改改
//! 1. 步骤 2：把 `panic!("{}", ...)` 换成 `std::panic::panic_any(42_i32)`，看 `downcast_ref::<&str>()` 和 `<String>` 都失败，要用 `<i32>`。
//! 2. 步骤 5：把 `stack_size(64 * 1024 * 1024)` 改成 `32 * 1024`，递归深度 100_000 会栈溢出，**整个进程被 abort**（不是 panic，不能 catch）。
//! 3. 步骤 3：把子线程的 `panic!` 换成 `std::process::exit(3)`，对比「线程 panic」与「进程退出」。
//! 4. 在 Cargo.toml 里加 `[profile.dev] panic = "abort"`（本实验室禁止改 Cargo.toml，请在自己的新项目里试）：线程 panic 就会变成整个进程中止。
//! 5. 步骤 1：给两个线程起同样的名字，看看是否报错（不会：名字只是标签，不要求唯一）。名字里放 `\0` 会 panic。

use std::thread;
use std::time::Duration;

fn step(n: u32, title: &str) {
    println!("\n── [{n}] {title} ──");
}

/// 展示「unwind 时 drop 照常执行」
struct Noisy(&'static str);
impl Drop for Noisy {
    fn drop(&mut self) {
        println!(
            "  [drop] {} 被销毁（线程名: {:?}）",
            self.0,
            thread::current().name()
        );
    }
}

/// 辅助：从 panic payload 里把消息尽量读出来
fn panic_message(payload: &(dyn std::any::Any + Send)) -> String {
    if let Some(s) = payload.downcast_ref::<&str>() {
        format!("&str: {s}")
    } else if let Some(s) = payload.downcast_ref::<String>() {
        format!("String: {s}")
    } else {
        "（不是字符串类型的 payload）".to_string()
    }
}

/// 递归求和，故意做深递归来消耗栈
fn deep_sum(n: u64) -> u64 {
    if n == 0 { 0 } else { n + deep_sum(n - 1) }
}

fn main() {
    step(1, "Builder：线程名 + 线程 id");
    println!("  主线程名 = {:?}", thread::current().name());
    // 普通 spawn 出来的线程没有名字
    let unnamed = thread::spawn(|| thread::current().name().map(String::from))
        .join()
        .unwrap();
    println!("  thread::spawn 出来的线程名 = {unnamed:?}");

    let handle = thread::Builder::new()
        .name("worker-1".to_string())
        .spawn(|| {
            let t = thread::current();
            format!("我是 {:?}", t.name())
        })
        .expect("系统创建线程失败"); // Builder::spawn 返回 io::Result
    println!(
        "  通过 JoinHandle 也能看到线程信息: name = {:?}",
        handle.thread().name()
    );
    println!("  子线程自述: {}", handle.join().unwrap());

    step(2, "join 返回 Err：读出 panic 的消息");
    let h_str = thread::Builder::new()
        .name("panic-str".into())
        .spawn(|| {
            panic!("字面量消息"); // payload 是 &'static str
        })
        .unwrap();
    let err = h_str.join().unwrap_err(); // 我们「知道」它会失败，所以 unwrap_err
    println!("  payload 类型与内容 -> {}", panic_message(&*err));

    let h_fmt = thread::Builder::new()
        .name("panic-fmt".into())
        .spawn(|| {
            let code = 42;
            panic!("带格式的消息 code={code}"); // payload 是 String
        })
        .unwrap();
    let err = h_fmt.join().unwrap_err();
    println!("  payload 类型与内容 -> {}", panic_message(&*err));

    step(3, "子线程 panic 不会杀死进程，其它线程不受影响");
    let healthy = thread::spawn(|| {
        thread::sleep(Duration::from_millis(50));
        "健康线程照常完成"
    });
    let doomed = thread::Builder::new()
        .name("doomed".into())
        .spawn(|| {
            let v: Vec<i32> = Vec::new();
            v[3] // 越界 panic
        })
        .unwrap();
    println!("  doomed.join() 是 Err ? {}", doomed.join().is_err());
    println!("  healthy.join() = {:?}", healthy.join().unwrap());
    println!("  主线程仍然活着");

    step(4, "panic 展开时，栈上的值会被 drop");
    let h = thread::Builder::new()
        .name("unwind".into())
        .spawn(|| {
            let _a = Noisy("资源 A");
            let _b = Noisy("资源 B");
            panic!("故意的");
        })
        .unwrap();
    let _ = h.join(); // 结果是 Err，这里不关心；`let _ =` 明确表示「我知道我忽略了它」

    step(5, "stack_size：给深递归一个大栈");
    // 默认：spawn 出来的线程栈约 2 MiB（可用环境变量 RUST_MIN_STACK 调整），主线程栈由操作系统决定（macOS 约 8 MiB）
    let big = thread::Builder::new()
        .name("big-stack".into())
        .stack_size(64 * 1024 * 1024) // 64 MiB 只是虚拟地址空间预留，用多少才占多少物理内存
        .spawn(|| deep_sum(100_000))
        .unwrap();
    println!("  deep_sum(100_000) = {}", big.join().unwrap());

    step(6, "Builder::spawn 的 Result：创建失败是 Err，不是 panic");
    // 正常情况下总是 Ok；资源耗尽（线程数上限、内存不足）时才是 Err。
    // thread::spawn 内部就是 Builder::new().spawn(..).expect("failed to spawn thread")
    let r = thread::Builder::new().spawn(|| 1 + 1);
    match r {
        Ok(h) => println!("  创建成功，结果 = {}", h.join().unwrap()),
        Err(e) => println!("  创建失败: {e}"),
    }
}
