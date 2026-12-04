//! api —— 「门面」（facade）模块：用 `pub use` 把内部深层路径重导出成扁平的公共接口。
//!
//! 好处：内部目录结构可以随便重构，只要门面不变，调用者不受影响。
//! 标准库、tokio、serde 等都这样做（例如 `std::collections::HashMap` 的真实定义并不在这个路径）。

// 重导出函数
pub use crate::restaurant::eat_at_restaurant;
// 重导出时改名：深层的 add_to_waitlist 对外叫 join_waitlist
pub use crate::restaurant::front_of_house::hosting::add_to_waitlist as join_waitlist;
// 一次导出多个类型（嵌套路径 + 大括号）
pub use crate::restaurant::back_of_house::{Appetizer, Breakfast};
