//! restaurant::back_of_house —— 后厨。
//!
//! 这里故意使用「旧风格」`mod.rs`：模块的代码在 `back_of_house/mod.rs`，
//! 子模块 kitchen 在 `back_of_house/kitchen.rs`。
//! 缺点：项目里会出现一堆叫 mod.rs 的文件，编辑器标签页里分不清。新项目优先 2018 风格。

use std::fmt;

pub mod kitchen;

/// pub struct：结构体本身公开，但字段默认私有——需要逐个字段写 pub。
pub struct Breakfast {
    pub toast: String,      // 公开字段：外部可读写
    seasonal_fruit: String, // 私有字段：外部既不能读也不能直接构造整个结构体
}

impl Breakfast {
    /// 因为有私有字段，外部必须通过这样的公开构造函数来创建。
    pub fn summer(toast: &str) -> Breakfast {
        Breakfast {
            toast: toast.to_string(),
            seasonal_fruit: String::from("桃子"),
        }
    }
}

impl fmt::Display for Breakfast {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // 同模块内可以读私有字段
        write!(f, "{} 吐司 + {}", self.toast, self.seasonal_fruit)
    }
}

/// pub enum：变体自动全部公开（枚举没有「私有变体」这个概念）。
#[derive(Debug)]
pub enum Appetizer {
    Soup,
    Salad,
}

/// 私有函数：只有 back_of_house 及其子模块（kitchen）能用。
fn fix_incorrect_order() {
    println!(
        "  [{}] 更正订单（私有函数，子模块 kitchen 通过 super:: 调用）",
        module_path!()
    );
}

/// pub(crate) 的辅助函数：kitchen 通过 super:: 调用它私有的兄弟——对子模块来说，父模块的私有项可见。
pub(crate) fn cook_dish(name: &str) {
    fix_incorrect_order();
    println!("  [{}] 开火炒 {name}", module_path!());
}
