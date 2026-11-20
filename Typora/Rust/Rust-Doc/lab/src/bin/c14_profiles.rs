//! # c14_profiles：dev 与 release 两个 profile 的可观察差异（14.1）
//!
//! 运行（dev）：`cargo run -p lab --bin c14_profiles`
//! 运行（release）：`cargo run --release -p lab --bin c14_profiles`
//!
//! 观察：
//!   - `cfg!(debug_assertions)`：dev 为 true，release 为 false。
//!   - `u8` 溢出：dev 下 `+` 会 panic（本程序用 catch_unwind 接住），release 下静默回绕成 0。
//!   - 同一个求和循环：release 通常比 dev 快 1~2 个数量级（耗时随机器不同，只看量级）。
//!   - `debug_assert!` 只在 dev 里检查。
//!
//! 试着改改：
//! 1. 在仓库根 Cargo.toml 的 `[profile.dev]` 里把 `opt-level` 改成 3，再不带 --release 运行，
//!    看循环耗时（注意：这会让整个工作区的 dev 构建变慢，试完请改回 0）。
//! 2. 把 `wrapping_add` 换成 `+`，在 release 下观察结果仍是 0，但 dev 下直接 panic。
//! 3. 把 `checked_add(1)` 的结果直接 `.unwrap()`：dev 和 release 都会 panic，
//!    因为 checked_* 的语义与 profile 无关。
//! 4. 故意写 `let x: u8 = 256;`：编译期报 `overflowing_literals` 错误（deny 级 lint，无 E 编号）。

use std::hint::black_box;
use std::panic::{self, AssertUnwindSafe};
use std::time::Instant;

fn main() {
    println!("== 1. 当前 profile 的线索 ==");
    // 编译期常量：debug_assertions 默认随 profile.*.debug-assertions 开关
    println!(
        "步骤 1: cfg!(debug_assertions) = {}",
        cfg!(debug_assertions)
    );
    println!(
        "步骤 2: 推断 profile = {}",
        if cfg!(debug_assertions) {
            "dev（未优化）"
        } else {
            "release（已优化）"
        }
    );

    println!("\n== 2. 溢出：显式 API 与裸 `+` ==");
    // black_box 阻止编译器在编译期就算出结果（否则会直接报 arithmetic_overflow 错误）
    let x: u8 = black_box(255);
    println!(
        "步骤 3: 255u8.checked_add(1)    = {:?}   (永远安全，与 profile 无关)",
        x.checked_add(1)
    );
    println!(
        "步骤 4: 255u8.wrapping_add(1)   = {}      (永远回绕)",
        x.wrapping_add(1)
    );
    println!(
        "步骤 5: 255u8.saturating_add(1) = {}    (永远饱和)",
        x.saturating_add(1)
    );

    // 临时静音 panic 信息，让输出整洁
    panic::set_hook(Box::new(|_| {}));
    let r = panic::catch_unwind(AssertUnwindSafe(|| x + black_box(1)));
    let _ = panic::take_hook();
    match r {
        Ok(v) => {
            println!("步骤 6: 裸 `255u8 + 1` = {v}   (release：overflow-checks 关闭，静默回绕)")
        }
        Err(_) => println!("步骤 6: 裸 `255u8 + 1` panic 了 (dev：overflow-checks 默认开启)"),
    }

    println!("\n== 3. debug_assert! ==");
    // release 下这行整个被编译器当作空操作；条件里的副作用也不会执行！
    let mut hits = 0;
    debug_assert!({
        hits += 1;
        true
    });
    println!("步骤 7: debug_assert! 里的表达式执行次数 = {hits}   (dev 为 1，release 为 0)");

    println!("\n== 4. 速度：同一个循环 ==");
    let start = Instant::now();
    let mut sum: u64 = 0;
    for i in 0..50_000_000u64 {
        sum = sum.wrapping_add(black_box(i) * 3);
    }
    let dt = start.elapsed();
    println!("步骤 8: sum = {sum}, 耗时 = {dt:.2?}  (对比两种模式下的耗时量级)");
}
