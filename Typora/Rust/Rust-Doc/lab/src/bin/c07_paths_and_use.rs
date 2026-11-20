//! # c07_paths_and_use：单文件里的内联模块——路径、私有性、use 的作用域、重导出
//!
//! 运行：`cargo run -p lab --bin c07_paths_and_use`
//!
//! 这是 `c07_modules`（多文件版）的「单文件迷你版」：所有模块都用 `mod name { ... }` 内联写在一个文件里，
//! 方便一眼看完整棵模块树。多文件拆分请看 `c07_modules/`。
//!
//! ## 观察什么
//! - 模块树：crate 根 → front_of_house → hosting / serving；用 `module_path!()` 打印当前位置。
//! - 私有性规则：子模块能看到祖先的私有项，祖先看不到子模块的私有项；兄弟之间只能看到对方的 `pub` 项。
//! - `use` 只在「它所在的作用域」里生效：把 `use` 写在 `mod` 外面，`mod` 里面并不能自动用它（要 `super::` 或在里面再 `use`）。
//! - `pub use` 重导出：把名字「接到」当前模块的公共接口上。
//!
//! ## 试着改改
//! 1. 取消注释 `main` 里的 `front_of_house::hosting::private_fn();` → E0603（function `private_fn` is private）。
//! 2. 把 `back_of_house::Breakfast { toast: .., seasonal_fruit: .. }` 写出来 → E0451（field `seasonal_fruit` of struct `Breakfast` is private）。
//! 3. 把 `customer` 模块里的 `use` 删掉，直接用 `hosting::add_to_waitlist()` → E0433（use of undeclared module `hosting`）。
//! 4. 在 `mod customer` 里把 `super::` 路径改成 `crate::front_of_house::...`，结果相同；理解 crate:: 与 super:: 的差别（绝对 vs 相对）。
//! 5. 在 `mod a { pub fn f() {} } mod b { pub fn f() {} }` 之后写 `use a::f; use b::f;` → E0252（the name `f` is defined multiple times）。

mod front_of_house {
    pub mod hosting {
        pub fn add_to_waitlist() {
            println!("  [{}] add_to_waitlist", module_path!());
        }

        #[allow(dead_code)] // 故意留一个私有函数：只用来演示「从外面调用会 E0603」
        fn private_fn() {}

        pub fn seat_at_table() {
            println!("  [{}] seat_at_table", module_path!());
            private_fn(); // 同模块内当然能调
        }
    }

    pub mod serving {
        pub fn take_order() {
            println!("  [{}] take_order", module_path!());
            // super:: 相对路径：往上一层（front_of_house）找 hosting（兄弟模块）
            super::hosting::seat_at_table();
        }
    }

    // 私有模块：只有 front_of_house 自己和它的子孙可见
    mod staff_room {
        pub fn rest() {
            println!("  [{}] rest（pub，但模块是私有的）", module_path!());
        }
    }

    pub fn call_staff_room() {
        // 父模块可以访问自己私有的子模块里的 pub 项
        staff_room::rest();
    }
}

mod back_of_house {
    pub struct Breakfast {
        pub toast: String,
        seasonal_fruit: String,
    }

    impl Breakfast {
        pub fn summer(toast: &str) -> Breakfast {
            Breakfast {
                toast: toast.to_string(),
                seasonal_fruit: "peaches".to_string(),
            }
        }
        pub fn fruit(&self) -> &str {
            &self.seasonal_fruit
        }
    }

    #[derive(Debug)]
    pub enum Appetizer {
        Soup,
        Salad,
    }
}

// use 的作用域：这条 use 只在「当前模块（crate 根）」生效。
use front_of_house::hosting;

mod customer {
    // 如果这里不写 use，直接写 hosting::add_to_waitlist() 会 E0433：这里看不到根里的 use。
    // 方式一：再写一条 use（绝对路径）
    use crate::front_of_house::hosting;

    pub fn eat_at_restaurant() {
        hosting::add_to_waitlist();
        // 方式二：不 use，用 super:: 回到根，再用根里的 use 名字（use 本身默认也是私有的，但子模块可见祖先的私有项）
        super::hosting::seat_at_table();
    }
}

// pub use：重导出。让外部可以写 `crate::dining::add_to_waitlist`，不必知道它真正住在哪。
mod dining {
    pub use crate::front_of_house::hosting::add_to_waitlist;
    pub use crate::front_of_house::serving::{self, take_order};
}

// 嵌套路径与 self：
use std::collections::{BTreeMap, HashSet};
use std::io::{self, Write};

// glob：把某个路径下所有「公开」项引入。适合 prelude 和 tests 里的 `use super::*;`
use back_of_house::Appetizer::*;

// 重名处理：as 重命名
use std::fmt::Result as FmtResult;
use std::io::Result as IoResult;

fn print_to_stdout() -> IoResult<()> {
    writeln!(io::stdout(), "  通过 io::Write 写到 stdout")
}

fn fmt_dummy() -> FmtResult {
    Ok(())
}

fn main() {
    println!("=== 单文件模块演示 ===");
    println!("  main 所在路径：{}", module_path!());

    println!("\n── 1. 绝对路径 vs 相对路径 ──");
    crate::front_of_house::hosting::add_to_waitlist(); // 绝对：从 crate 根
    front_of_house::hosting::add_to_waitlist(); // 相对：从当前模块（根）
    // front_of_house::hosting::private_fn(); // ← E0603：私有函数

    println!("\n── 2. 惯用的 use：函数引入父模块，类型引入自身 ──");
    hosting::add_to_waitlist(); // 通过上面的 `use front_of_house::hosting;`
    let mut m = BTreeMap::new(); // 类型：use std::collections::BTreeMap
    m.insert(1, "一");
    let set: HashSet<i32> = [1, 2, 2, 3].into_iter().collect();
    println!("  BTreeMap = {m:?}，HashSet 大小 = {}", set.len());

    println!("\n── 3. 子模块通过 super:: 访问兄弟 ──");
    front_of_house::serving::take_order();
    front_of_house::call_staff_room();

    println!("\n── 4. use 的作用域 ──");
    customer::eat_at_restaurant();

    println!("\n── 5. pub use 重导出 ──");
    dining::add_to_waitlist(); // 实际定义在 front_of_house::hosting
    dining::take_order(); // 同上
    dining::serving::take_order(); // `self` 嵌套写法重导出了整个模块

    println!("\n── 6. 结构体字段私有 vs 枚举变体全部公开 ──");
    let mut meal = back_of_house::Breakfast::summer("Rye");
    meal.toast = String::from("Wheat"); // pub 字段可改
    println!(
        "  吐司 {}，水果 {}（只能通过方法读私有字段）",
        meal.toast,
        meal.fruit()
    );
    // meal.seasonal_fruit = String::from("blueberries"); // ← E0616：私有字段
    let order1 = Soup; // use back_of_house::Appetizer::* 之后可直接写变体名
    let order2 = back_of_house::Appetizer::Salad;
    println!("  {order1:?}, {order2:?}");

    println!("\n── 7. 重名冲突：as 改名 / 引入父模块 ──");
    println!(
        "  io 的 Result：{:?}，fmt 的 Result：{:?}",
        print_to_stdout().is_ok(),
        fmt_dummy()
    );

    println!("\n── 8. 函数内也可以 use（作用域更小）──");
    {
        use std::collections::VecDeque;
        let mut q = VecDeque::new();
        q.push_back(1);
        q.push_front(0);
        println!("  VecDeque = {q:?}（这条 use 只在这个块里有效）");
    }

    println!("\n=== 结束 ===");
}
