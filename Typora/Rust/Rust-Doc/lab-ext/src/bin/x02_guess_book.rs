//! # x02_guess_book:官方书最终版猜数字(逐字对应 docs/ch02-guessing-game.md 里的最终清单)
//!
//! 运行(这个程序直接读真正的 stdin,所以默认**不会**阻塞等你输入):
//! - `cargo run -p lab-ext --bin x02_guess_book`
//!   在终端里直接运行时,只打印使用说明并退出。
//! - `seq 1 100 | cargo run -p lab-ext --bin x02_guess_book`
//!   用管道把 1 到 100 依次当作猜测喂给它,一定会在某一行猜中并结束。
//! - `printf '50\nabc\n\n25\n' | cargo run -p lab-ext --bin x02_guess_book`
//!   混入坏输入:`abc` 和空行会被 `continue` 悄悄跳过(没有提示)。
//! - `cargo run -p lab-ext --bin x02_guess_book -- --interactive`  真玩,Ctrl-C 退出。
//!
//! 对应文档:docs/ch02-guessing-game.md。
//! 带“重复输入保护 / 脚本模式 / 种子”的改良版见 `x02_guess_rand`;纯标准库版见 `lab` 的 `c02_guess_game`。
//!
//! ## 和官方书的差异(都在 `main` 外面,`book_game` 里是书里的代码)
//! - 官方书当前用 rand 0.10(`use rand::prelude::*`),本仓库锁在 rand 0.9,所以这里写 `use rand::Rng;`。
//! - 书里的版本在 stdin 被关闭(EOF)后会死循环:`read_line` 返回 `Ok(0)`,`"".parse()` 失败,`continue`,再读……
//!   为了不让“管道输完了还卡在循环里”,这里在 `read_line` 返回 0 时 `return`——这是唯一加的一处。
//!
//! ## 观察什么
//! - 无效输入(`abc`、空行、`-3`)被 `Err(_) => continue` 直接丢弃,程序不崩。
//! - 用 `seq 1 100` 喂入,一定在“猜到答案那一行”打印 `You win!` 并 `break`。
//!
//! ## 试着改改
//! 1. 把 `Err(_) => continue` 改成 `Err(_) => break`:任何坏输入都会直接结束游戏。
//! 2. 去掉 `Ordering::Equal` 分支里的 `break`,观察赢了之后游戏仍继续(无限循环,管道用完才停)。
//! 3. 把 `use rand::Rng;` 注释掉。预期:`error[E0599]: no method named `random_range` found for struct `ThreadRng` in the current scope`。
//! 4. 把 `let guess: u32` 改成 `let guess: u8`,再喂入 `300`:parse 失败(超出 u8),被当作无效输入跳过。
//! 5. 去掉 `println!("The secret number is: ...")` 前面的注释符号,调试时直接看答案。

use std::cmp::Ordering;
use std::io::{self, IsTerminal};

use rand::Rng;

fn main() {
    let interactive = std::env::args().any(|a| a == "--interactive");
    if io::stdin().is_terminal() && !interactive {
        println!("这个程序直接读 stdin。三种用法:");
        println!("  seq 1 100 | cargo run -p lab-ext --bin x02_guess_book");
        println!("  printf '50\\nabc\\n\\n25\\n' | cargo run -p lab-ext --bin x02_guess_book");
        println!("  cargo run -p lab-ext --bin x02_guess_book -- --interactive");
        return;
    }
    book_game();
}

fn book_game() {
    println!("Guess the number!");

    let secret_number = rand::rng().random_range(1..=100);

    // println!("The secret number is: {secret_number}");

    loop {
        println!("Please input your guess.");

        let mut guess = String::new();

        let bytes = io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");
        if bytes == 0 {
            // 唯一的加法:输入结束(EOF)就退出,否则管道读完后会死循环
            println!("(input ended)");
            return;
        }

        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };

        println!("You guessed: {guess}");

        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal => {
                println!("You win!");
                break;
            }
        }
    }
}
