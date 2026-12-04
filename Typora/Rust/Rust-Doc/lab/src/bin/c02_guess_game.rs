//! # c02_guess_game:猜数字游戏(只用标准库)
//!
//! 运行:
//! - `cargo run -p lab --bin c02_guess_game`                      (默认:脚本输入 + 固定答案 37,可重复)
//! - `cargo run -p lab --bin c02_guess_game -- --secret 80`       (脚本输入,自己指定答案,看分支怎么变)
//! - `cargo run -p lab --bin c02_guess_game -- --interactive`     (真玩:键盘输入,答案随机)
//! - `cargo run -p lab --bin c02_guess_game -- --interactive --secret 5` (真玩,但答案固定,调试用)
//!
//! 对应文档:docs/ch02-guessing-game.md(完整代码与逐行讲解)
//! 用第三方 `rand` 的版本见 `cargo run -p lab-ext --bin x02_guess_rand`。
//!
//! ## 观察什么
//! - 脚本输入里混了坏数据(`abc`、空行、`-3`、`101`):程序不崩,提示后继续——
//!   这就是书里“Handling Invalid Input”那一节要达成的效果。
//! - 标准库没有随机数。这里用 `RandomState`(HashMap 用来防哈希攻击的随机种子)
//!   凑了一个“够玩”的随机数;正经用请上 `rand` crate。
//! - 游戏逻辑 `play` 只依赖 `impl BufRead`,不关心输入是键盘还是脚本,所以能测试。
//!
//! ## 试着改改
//! 1. 把 `Err(_) => {...; continue}` 换成 `Err(_) => break`,看遇到坏输入时程序的行为变化。
//! 2. 在 `match guess.cmp(&secret)` 里去掉 `Ordering::Equal` 分支,预期 `error[E0004]: non-exhaustive patterns`。
//! 3. 把 `let guess: u32` 改成 `let guess: u8`,然后输入 `300` 看提示(parse 会报“number too large”)。
//! 4. 把 `secret: u32` 改成 `secret: u64`。预期 `error[E0308]: mismatched types`。
//! 5. 去掉 `loop` 外面的函数拆分,把所有代码放回 main(像书里那样),体会拆出 `play` 的好处。

use std::cmp::Ordering;
use std::collections::hash_map::RandomState;
use std::hash::BuildHasher;
use std::io::{self, BufRead};

/// 玩一局,返回猜了几次;输入提前结束(EOF)时返回 None。
/// `echo` 为 true 时,把读到的每一行回显出来(脚本模式下用,让输出看起来像一场真实对局)。
fn play(input: &mut impl BufRead, secret: u32, echo: bool) -> Option<u32> {
    let mut attempts = 0;

    loop {
        println!("请输入你的猜测(1~100):");

        let mut guess = String::new();
        let bytes = input.read_line(&mut guess).expect("读取失败");
        if bytes == 0 {
            // Ok(0) = EOF:没有更多输入了。不处理就会无限循环。
            println!("(输入结束,放弃本局)");
            return None;
        }
        if echo {
            println!("> {}", guess.trim_end());
        }

        // 遮蔽:String -> u32。不是数字就提示并 continue(不 panic)
        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(e) => {
                println!("  这不是一个有效的非负整数({e}),再试一次。");
                continue;
            }
        };

        // 范围检查:parse 成功只说明“是个 u32”,不代表在 1..=100 里
        if !(1..=100).contains(&guess) {
            println!("  请输入 1 到 100 之间的数。");
            continue;
        }

        attempts += 1;
        println!("你猜的是:{guess}");

        match guess.cmp(&secret) {
            Ordering::Less => println!("  太小了!"),
            Ordering::Greater => println!("  太大了!"),
            Ordering::Equal => {
                println!("  你赢了!用了 {attempts} 次。");
                return Some(attempts); // 也可以 break 出去再返回
            }
        }
    }
}

/// 不依赖第三方库的“够用”的随机数:每个 RandomState 在创建时由操作系统给一个随机种子。
fn random_1_to_100() -> u32 {
    let r = RandomState::new().hash_one(0_u8); // hash_one 返回 u64
    (r % 100) as u32 + 1
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let interactive = args.iter().any(|a| a == "--interactive");
    // `--secret N`:找到 "--secret" 的位置,取它后面那个参数
    let fixed_secret: Option<u32> = args
        .iter()
        .position(|a| a == "--secret")
        .and_then(|i| args.get(i + 1))
        .and_then(|s| s.parse().ok());

    println!("== 猜数字游戏 ==");
    let secret = fixed_secret.unwrap_or(if interactive { random_1_to_100() } else { 37 });
    if fixed_secret.is_some() || !interactive {
        // 调试期间把答案打出来(书里也是这么做的,发布前要删掉)
        println!("[调试] 答案是 {secret}");
    }

    if interactive {
        let stdin = io::stdin();
        let _ = play(&mut stdin.lock(), secret, false);
    } else {
        // 脚本输入:包含好数据和坏数据
        let script = "50\n  25 \nabc\n\n-3\n101\n37\n";
        let _ = play(&mut script.as_bytes(), secret, true);
    }
}
