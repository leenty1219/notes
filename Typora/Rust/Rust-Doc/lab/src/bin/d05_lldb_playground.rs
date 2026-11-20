//! # d05_lldb_playground：专门给调试器准备的靶子程序
//!
//! 运行：`cargo run -p lab --bin d05_lldb_playground`
//! 调试：先 `cargo build -p lab --bin d05_lldb_playground`，再
//!       `rust-lldb target/debug/d05_lldb_playground`
//!       （命令清单见 docs/x05-debugging-and-performance.md「用 lldb 调试」）
//! 观察：程序本身只打印几行；真正的玩法是在 `checkpoint()` 处下断点，
//!       用 `frame variable` 查看 Vec / String / HashMap / 结构体 / 枚举，
//!       再用 `up` 回到 main 栈帧看局部变量。
//!
//! 试着改改：
//! 1. 在 lldb 里 `breakpoint set -n checkpoint`，`run`，`up`，`frame variable`。
//! 2. 把 `Cargo` profile 设为 release 再调试（`cargo build --release`）：很多变量显示 `<optimized out>`。
//! 3. 在 lldb 里 `expression scores.len()` 之类的调用，对比能否成功（取决于是否带符号与内联）。
//! 4. 把 `checkpoint` 上的 `#[inline(never)]` 删掉，release 下断点可能找不到这个函数（被内联掉了）。

use std::collections::HashMap;
use std::hint::black_box;

#[allow(dead_code)] // 这些字段只是给调试器看的，程序本身不读取
#[derive(Debug, Clone)]
struct Player {
    name: String,
    level: u32,
    tags: Vec<&'static str>,
}

#[allow(dead_code)] // 这些字段只是给调试器看的，程序本身不读取
#[derive(Debug)]
enum Event {
    Joined(Player),
    Scored { who: String, points: i64 },
    Left,
}

/// 断点靶子：`#[inline(never)]` 保证它在 release 下也是一个真实存在的函数。
#[inline(never)]
fn checkpoint(label: &str, n: usize) -> usize {
    println!("[checkpoint] {label}: n = {n}");
    black_box(n) + 1 // 在这一行下断点：break set -f d05_lldb_playground.rs -l <行号>
}

fn main() {
    let player = Player {
        name: "Ferris".to_string(),
        level: 7,
        tags: vec!["crab", "orange"],
    };
    let numbers: Vec<i32> = (1..=5).map(|x| x * x).collect();
    let mut scores: HashMap<String, i64> = HashMap::new();
    scores.insert("alice".into(), 90);
    scores.insert("bob".into(), 72);
    #[allow(clippy::useless_vec)] // 故意用 Vec：想在调试器里看 Vec<enum> 的样子
    let events = vec![
        Event::Joined(player.clone()),
        Event::Scored {
            who: "alice".into(),
            points: 10,
        },
        Event::Left,
    ];
    let text = String::from("你好 lldb");
    let maybe: Option<&str> = Some("hi");

    let total = checkpoint("main", numbers.len() + scores.len() + events.len());
    println!("total = {total}");
    println!("{player:?} {text} {maybe:?}");
}
