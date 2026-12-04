//! restaurant 模块的「根文件」。
//!
//! 2018 风格：`restaurant.rs` 与同名目录 `restaurant/` 并列；
//! 子模块 `front_of_house` 的代码在 `restaurant/front_of_house.rs`。
//! （旧风格是 `restaurant/mod.rs`，两种不能同时存在，见 back_of_house。）

pub mod back_of_house; // 在 restaurant/back_of_house/mod.rs
pub mod front_of_house; // 在 restaurant/front_of_house.rs

/// 在父模块里使用子模块：相对路径 + 绝对路径都可以。
pub fn eat_at_restaurant() {
    println!("  [{}] 开始用餐流程", module_path!());
    // 相对路径：从当前模块（restaurant）往下走
    front_of_house::hosting::add_to_waitlist();
    // 绝对路径：从 crate 根出发
    crate::restaurant::front_of_house::serving::take_order("宫保鸡丁");
    // 子模块里 pub(in crate::restaurant) 的函数，在 restaurant 这一层也能调用：
    front_of_house::hosting::audit_log("用餐流程结束");
}
