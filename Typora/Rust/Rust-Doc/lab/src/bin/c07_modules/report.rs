//! report —— 演示 `use` 的各种写法，以及从「外部」视角看到的可见性。

// 1) 函数：引入「父模块」，调用时写 hosting::xxx，让读者一眼看出函数来自哪里（社区惯例）
use crate::restaurant::front_of_house::hosting;
// 2) 结构体 / 枚举 / trait：引入「类型本身」（惯例）
use std::collections::HashMap;
// 3) 重名冲突：两个 Result —— 引入父模块，或者用 as 改名
use std::fmt;
use std::io::Result as IoResult;
// 4) 嵌套路径：把同一前缀的合并成一条 use
use std::{
    cmp::Ordering,
    io::{self, Write}, // self 表示 std::io 本身，这样既能写 io::stdout()，又引入了 Write trait
};
// 5) `as _`：只引入 trait 的方法（不引入名字），避免命名冲突
use std::fmt::Write as _;

fn parse_flag(s: &str) -> fmt::Result {
    // fmt::Result 与 IoResult 同时存在，互不冲突
    if s.is_empty() {
        Err(fmt::Error)
    } else {
        Ok(())
    }
}

fn flush_stdout() -> IoResult<()> {
    io::stdout().flush() // Write trait 是通过 `io::{self, Write}` 引入的
}

pub fn show_use_forms() {
    println!("  [{}]", module_path!());
    hosting::seat_at_table(); // 函数：父模块::函数
    let mut m: HashMap<&str, u32> = HashMap::new(); // 类型：直接用类型名
    m.insert("a", 1);
    println!("  HashMap 里有 {} 个键", m.len());
    println!(
        "  fmt::Result 冲突演示：{:?} / {:?}",
        parse_flag(""),
        parse_flag("x")
    );
    println!("  io::Result 改名为 IoResult：{:?}", flush_stdout().is_ok());
    println!("  Ordering（嵌套路径）：{:?}", 1.cmp(&2) == Ordering::Less);
    let mut s = String::new();
    write!(s, "{}-{}", 1, 2).unwrap(); // fmt::Write 的 write! 方法来自 `use ... as _`
    println!("  `as _` 引入 fmt::Write：write! 到 String 得到 {s:?}");
}

pub fn show_visibility() {
    println!("  [{}]", module_path!());
    // 公开的：随便调
    hosting::add_to_waitlist();
    println!(
        "  pub(crate) 的 queue_length() = {}（整个 crate 都能调）",
        hosting::queue_length()
    );
    println!(
        "  pub 暴露私有函数的结果 lucky_table() = {}",
        hosting::lucky_table()
    );
    // 下面三行取消注释都会编译失败：
    // hosting::reserve_capacity();        // E0603：pub(super)，report 不在 front_of_house 子树内
    // hosting::audit_log("x");            // E0603：pub(in crate::restaurant)，report 不在 restaurant 子树内
    // hosting::secret_table_number();     // E0603：私有函数
}
