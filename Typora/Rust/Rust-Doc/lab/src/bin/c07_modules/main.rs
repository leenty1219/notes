//! # c07_modules：多文件模块全景（嵌套目录、pub(crate)、pub(super)、pub use、glob、self/super/crate）
//!
//! 运行：`cargo run -p lab --bin c07_modules`
//! 测试：`cargo test -p lab --bin c07_modules`（hosting.rs 里有一个 `#[cfg(test)]` 测试模块）
//!
//! 这是一个「目录型」demo：`lab/src/bin/c07_modules/main.rs` 是 crate 根（相当于 src/main.rs），
//! 下面的文件和目录与模块树一一对应——
//!
//! ```text
//! crate (main.rs)
//! ├── mod restaurant          ← restaurant.rs            （2018 风格：同名 .rs + 同名目录）
//! │   ├── mod front_of_house  ← restaurant/front_of_house.rs
//! │   │   ├── mod hosting     ← restaurant/front_of_house/hosting.rs
//! │   │   └── mod serving     ← restaurant/front_of_house/serving.rs
//! │   └── mod back_of_house   ← restaurant/back_of_house/mod.rs （旧风格 mod.rs，对比用）
//! │       └── mod kitchen     ← restaurant/back_of_house/kitchen.rs
//! ├── mod api                 ← api.rs         （门面：pub use 重导出，扁平化对外接口）
//! ├── mod prelude             ← prelude.rs     （自建 prelude：一次 glob 引入常用项）
//! └── mod report              ← report.rs      （演示 use 的各种写法）
//! ```
//!
//! ## 观察什么
//! - 每个函数打印 `module_path!()`：直接看到它在模块树里的完整路径。
//! - `mod xxx;` 只是「声明」+「告诉编译器去哪个文件找」，不是 include；整棵树只在根上声明一次。
//! - 可见性：`pub` / `pub(crate)` / `pub(super)` / `pub(in 路径)` / 私有，各自到哪一层可见。
//! - 门面模式：`api` 把深层路径扁平成 `api::join_waitlist`，调用者不需要知道内部目录结构。
//!
//! ## 试着改改
//! 1. 在 main 里直接调用 `restaurant::front_of_house::hosting::reserve_capacity()` → E0603（function `reserve_capacity` is private）：它是 `pub(super)`，只有 front_of_house 及其子模块能用。
//! 2. 把 `restaurant.rs` 里的 `pub mod front_of_house;` 改成 `mod front_of_house;`，再从 main 访问 → E0603（module `front_of_house` is private）。
//! 3. 同时存在 `restaurant/back_of_house.rs` 和 `restaurant/back_of_house/mod.rs` → E0761（file for module found at both）。
//! 4. 给 `Breakfast` 的私有字段 `seasonal_fruit` 在 main 里赋值 → E0616（field is private）；用结构体字面量构造 → E0451。
//! 5. 在 `kitchen.rs` 里把 `use crate::...` 改成 `use restaurant::...`（忘了 crate::/super::）→ E0432（unresolved import，2018+ 路径必须以 crate/self/super/外部 crate 名开头）。

// ───── 模块声明：整棵树只在这里（和各级模块文件里）用 `mod` 声明一次 ─────
mod api;
mod prelude;
mod report;
mod restaurant;

// `use` 的几种写法集中在 report.rs 演示；这里用自建 prelude 一次拿到常用项：
use prelude::*;

fn main() {
    println!("=== c07_modules：多文件模块全景 ===");
    println!("  main 所在模块：{}（crate 根）", module_path!());

    println!("\n── 1. 绝对路径 / 相对路径 ──");
    // 绝对路径：从 crate 根出发（同 crate 内用 crate::）
    crate::restaurant::front_of_house::hosting::add_to_waitlist();
    // 相对路径：从当前模块（这里是根）出发
    restaurant::front_of_house::hosting::seat_at_table();
    // 外部 crate 的绝对路径以 crate 名开头，例如 std::collections::HashMap

    println!("\n── 2. 门面（pub use 重导出）：api::xxx 对外扁平 ──");
    api::join_waitlist(); // 其实就是 restaurant::front_of_house::hosting::add_to_waitlist
    api::eat_at_restaurant();

    println!("\n── 3. 自建 prelude + glob：use prelude::*; 之后直接用 ──");
    let b = Breakfast::summer("黑麦");
    println!("  Breakfast：{b}");
    println!("  可以直接读 pub 字段 toast = {}", b.toast);
    // println!("{}", b.seasonal_fruit);   // ← E0616：私有字段
    let mut b2 = b;
    b2.toast = "白面包".to_string(); // pub 字段可以改
    println!("  改了 toast：{b2}");
    let order = [Appetizer::Soup, Appetizer::Salad]; // pub enum：变体自动全部 pub
    println!("  开胃菜：{order:?}");

    println!("\n── 4. use 的各种写法（report.rs） ──");
    report::show_use_forms();

    println!("\n── 5. 可见性矩阵（实际调用能走通的） ──");
    report::show_visibility();

    println!("\n── 6. crate:: / self:: / super:: ──");
    restaurant::back_of_house::kitchen::cook_for_table();

    println!("\n=== 结束 ===");
}
