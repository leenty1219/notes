//! prelude —— 自建的「常用项一次引入」模块，标准库的 `std::prelude` 也是这个套路。
//! 使用者写一行 `use crate::prelude::*;` 就能拿到下面这些名字。

pub use crate::api::{Appetizer, Breakfast};
