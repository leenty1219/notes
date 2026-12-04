//! # d05_dbg_and_panic：dbg!、panic 钩子、Backtrace、catch_unwind
//!
//! 运行：`cargo run -p lab --bin d05_dbg_and_panic`
//! 带回溯运行：`RUST_BACKTRACE=1 cargo run -p lab --bin d05_dbg_and_panic`
//! 观察：stderr 里的 `[lab/src/bin/...:行号:列号] 表达式 = 值`（dbg! 输出）、
//!       自定义 panic 钩子打印的位置、`Backtrace::force_capture` 抓到的栈帧数。
//!
//! 试着改改：
//! 1. 把 `dbg!(a * 2)` 改成 `dbg!(v)` 之后再用 `v`：编译错误 E0382（dbg! 会拿走所有权，要传 `&v`）。
//! 2. 去掉 `panic::set_hook` 那一段，对比默认 panic 信息的格式。
//! 3. 用 `RUST_BACKTRACE=full` 运行，对比帧数量。
//! 4. 把 `panic = "abort"` 想象放进 Cargo.toml：catch_unwind 将抓不到 panic（进程直接终止）。

use std::backtrace::Backtrace;
use std::panic;

#[derive(Debug)]
struct Point {
    x: i32,
    y: i32,
}

fn divide(a: i32, b: i32) -> i32 {
    a / b // b == 0 会 panic: attempt to divide by zero
}

fn main() {
    println!("--- 1. dbg!：打印到 stderr，并且把值原样返回 ---");
    let a = 21;
    let b = dbg!(a * 2) + 1; // dbg!(表达式) 的值就是表达式的值，可以直接嵌在计算里
    println!("b = {b}");
    let p = Point { x: 1, y: 2 };
    dbg!(&p); // 传引用，p 不会被 move
    println!("{{:?}} = {:?}", p);
    println!("{{:#?}} =\n{:#?}", p);
    println!("p.x + p.y = {}", p.x + p.y);

    println!("\n--- 2. 自定义 panic 钩子 ---");
    panic::set_hook(Box::new(|info| {
        let loc = info
            .location()
            .map(|l| format!("{}:{}", l.file(), l.line()))
            .unwrap_or_default();
        let msg = if let Some(s) = info.payload().downcast_ref::<&str>() {
            s.to_string()
        } else if let Some(s) = info.payload().downcast_ref::<String>() {
            s.clone()
        } else {
            "<非字符串 payload>".into()
        };
        println!("[钩子] 在 {loc} 发生 panic：{msg}");
    }));

    println!("\n--- 3. catch_unwind：把 panic 当成 Result 接住（仅限边界场景） ---");
    let r = panic::catch_unwind(|| divide(1, 0));
    println!("catch_unwind 返回 is_err = {}", r.is_err());
    let r = panic::catch_unwind(|| divide(10, 2));
    println!("正常路径 = {:?}", r);

    println!("\n--- 4. std::backtrace::Backtrace ---");
    // force_capture：不管环境变量，强制抓；Backtrace::capture() 则只在 RUST_BACKTRACE 开启时抓
    let bt = Backtrace::force_capture();
    let text = bt.to_string();
    println!(
        "抓到的回溯文本共 {} 行（含 main 帧: {}）",
        text.lines().count(),
        text.contains("d05_dbg_and_panic")
    );
    println!(
        "Backtrace::capture() 状态: {:?}",
        Backtrace::capture().status()
    );

    let _ = panic::take_hook(); // 恢复默认钩子
    println!("\n--- 5. 恢复默认钩子后，未捕获的 panic 会终止线程 ---");
    let h = std::thread::spawn(|| {
        let v: Vec<i32> = vec![];
        v[3] // 下标越界
    });
    println!("子线程 join 结果 is_err = {}", h.join().is_err());
}
