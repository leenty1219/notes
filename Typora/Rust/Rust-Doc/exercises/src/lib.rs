//! # 练习题（exercises）
//!
//! 每个模块对应一章的内容，模块名里的 `exNN` 是章节号。
//! 函数体都是 `todo!()`，把它们填上，直到 `cargo test -p exercises` 全部通过。
//!
//! 做法：
//!
//! 1. 打开模块文件，先读开头注明的章节。
//! 2. 只替换 `todo!()`，不要改函数签名，也不要改 `tests` 模块。
//! 3. 只跑一个练习，例如 `cargo test -p exercises ex03_variables`。
//! 4. 做完后对照 `solutions/` 里的同名模块。
//!
//! 现在没有任何实现，所以测试会因为 `todo!()` 而 panic，信息是 `not yet implemented`。
//!
//! 在仓库根目录运行：
//!
//! ```bash
//! cargo test -p exercises
//! ```

// 骨架里的参数、字段和 import 暂时没被用到，关掉这些警告，免得干扰阅读。
#![allow(unused_imports, unused_mut, unused_variables, dead_code)]

pub mod ex03_variables;
pub mod ex03_integer_overflow;
pub mod ex03_control_flow;
pub mod ex04_ownership;
pub mod ex04_borrowing;
pub mod ex05_structs;
pub mod ex05_struct_update;
pub mod ex06_enums;
pub mod ex06_option;
pub mod ex07_modules;
pub mod ex08_vec;
pub mod ex08_hashmap;
pub mod ex08_strings;
pub mod ex09_result;
pub mod ex09_let_else;
pub mod ex10_generics;
pub mod ex10_traits;
pub mod ex10_lifetimes;
pub mod ex11_testing;
pub mod ex12_minigrep;
pub mod ex13_closures;
pub mod ex13_iterator_adapters;
pub mod ex13_custom_iterator;
pub mod ex14_semver;
pub mod ex15_box_list;
pub mod ex15_mybox;
pub mod ex15_rc_refcell;
pub mod ex16_threads;
pub mod ex16_channel;
pub mod ex16_mutex;
pub mod ex17_block_on;
pub mod ex17_countdown;
