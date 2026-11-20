//! # x02_guess_rand:猜数字游戏(第三方 `rand` 0.9 版,和官方书一致的写法)
//!
//! 运行:
//! - `cargo run -p lab-ext --bin x02_guess_rand`                  (默认:脚本输入 + 随机答案;答案会打印出来)
//! - `cargo run -p lab-ext --bin x02_guess_rand -- --seed 42`     (固定种子:每次答案相同,可重复)
//! - `cargo run -p lab-ext --bin x02_guess_rand -- --interactive` (真玩:键盘输入,答案随机且不显示)
//!
//! 对应文档:docs/ch02-guessing-game.md(“Generating a Secret Number”)
//! 纯标准库版本见 `cargo run -p lab --bin c02_guess_game`。
//!
//! ## 关于版本
//! 官方书目前用的是 `rand = "0.10"`(trait 叫 `RngExt`,写 `use rand::prelude::*;`),
//! 本仓库的 `lab-ext` 锁在 `rand = "0.9"`(trait 叫 `Rng`,写 `use rand::Rng;`)。
//! 两个版本里 `rand::rng().random_range(1..=100)` 这一句的写法是一样的,区别只在 `use`。
//! rand 0.8 及以前的 `thread_rng()` / `gen_range()` 在 0.9 里已被改名为 `rng()` / `random_range()`
//! (`gen` 是 Rust 2024 的保留关键字,这正是改名的原因)。
//!
//! ## 观察什么
//! - `rand::rng()` 返回线程本地的随机数发生器(由操作系统播种),不需要自己保存。
//! - 同一个种子 `StdRng::seed_from_u64(42)` 得到的序列永远一样——写测试和复现 bug 时很有用。
//! - 用户猜的次数、提示语和 std-only 版本完全一致,只有“答案从哪来”不同。
//!
//! ## 试着改改
//! 1. 把 `use rand::Rng;` 注释掉。预期:`error[E0599]: no method named `random_range` found for struct `ThreadRng``,
//!    并带有 “trait `Rng` which provides `random_range` is implemented but not in scope” 的提示。
//!    这是 Rust 新手最常撞的墙:方法来自 trait,trait 不在作用域里就调不了。
//! 2. 把 `1..=100` 改成 `1..100`,多跑几次,答案永远不会是 100(右开区间)。
//! 3. 把 `--seed 42` 换成别的数,对比答案;再用同一个种子跑两次,确认答案相同。
//! 4. 把 `u32` 全部改成 `i8`,看 `random_range(1..=100)` 是否还能工作(i8 最大 127,够用)。
//!    再改成 `1..=200` 看看会发生什么(提示:字面量越界的 lint 错误 `overflowing_literals`)。

use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};
use std::cmp::Ordering;
use std::io::{self, BufRead};

/// 玩一局。`input` 可以是键盘也可以是脚本。返回猜的次数,输入提前结束返回 None。
fn play(input: &mut impl BufRead, secret: u32, echo: bool) -> Option<u32> {
    let mut attempts = 0;
    loop {
        println!("请输入你的猜测(1~100):");
        let mut guess = String::new();
        if input.read_line(&mut guess).expect("读取失败") == 0 {
            println!("(输入结束,放弃本局)");
            return None;
        }
        if echo {
            println!("> {}", guess.trim_end());
        }

        let guess: u32 = match guess.trim().parse() {
            Ok(n) => n,
            Err(_) => {
                println!("  请输入数字!");
                continue;
            }
        };

        attempts += 1;
        match guess.cmp(&secret) {
            Ordering::Less => println!("  {guess}:太小了!"),
            Ordering::Greater => println!("  {guess}:太大了!"),
            Ordering::Equal => {
                println!("  {guess}:你赢了!用了 {attempts} 次。");
                return Some(attempts);
            }
        }
    }
}

/// 二分法脚本:对任何答案,最多 7 次必中。用来在“脚本模式”里生成不会输的输入。
fn binary_search_script(secret: u32) -> String {
    let (mut lo, mut hi) = (1_u32, 100_u32);
    let mut script = String::from("abc\n"); // 先来一个坏输入
    loop {
        let mid = (lo + hi) / 2;
        script.push_str(&format!("{mid}\n"));
        match mid.cmp(&secret) {
            Ordering::Less => lo = mid + 1,
            Ordering::Greater => hi = mid - 1,
            Ordering::Equal => return script,
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let interactive = args.iter().any(|a| a == "--interactive");
    let seed: Option<u64> = args
        .iter()
        .position(|a| a == "--seed")
        .and_then(|i| args.get(i + 1))
        .and_then(|s| s.parse().ok());

    println!("[步骤1] 生成答案");
    let secret: u32 = match seed {
        Some(s) => {
            // 有种子:StdRng 是可复现的伪随机数发生器
            println!("  使用种子 {s}:每次运行答案都相同");
            StdRng::seed_from_u64(s).random_range(1..=100)
        }
        None => {
            // 没种子:线程本地发生器,由操作系统给种子,每次都不同
            rand::rng().random_range(1..=100)
        }
    };

    if interactive {
        println!("[步骤2] 开始游戏(Ctrl-D 退出)");
        let stdin = io::stdin();
        let _ = play(&mut stdin.lock(), secret, false);
    } else {
        println!("  [调试] 答案是 {secret}(交互模式下不会显示)");
        println!("[步骤2] 脚本玩家用二分法玩一局");
        let script = binary_search_script(secret);
        let _ = play(&mut script.as_bytes(), secret, true);
    }

    println!("[步骤3] 顺便看看 rand 0.9 的其他常用 API");
    let mut rng = StdRng::seed_from_u64(7);
    println!(
        "  掷骰子(1..=6)×5   : {:?}",
        (0..5).map(|_| rng.random_range(1..=6)).collect::<Vec<u8>>()
    );
    println!(
        "  random::<f64>()    : {:.4}(0.0 <= x < 1.0)",
        rng.random::<f64>()
    );
    println!("  random_bool(0.5)   : {}", rng.random_bool(0.5));
}
