//! # c05_rectangle_methods：书里的「长方形」例子，从元组一路重构到方法
//!
//! 运行：`cargo run -p lab --bin c05_rectangle_methods`
//!
//! ## 观察什么
//! - 三版实现：元组 → 结构体 → 方法，可读性逐级提高。
//! - `{:?}` 与 `{:#?}`（美化输出）和 `dbg!`（打印文件行号 + 表达式 + 值，输出到 stderr，并且返回所有权）。
//! - `&self` / `&mut self` / `self` 三种接收者各自的语义。
//! - 关联函数（没有 self，`Rectangle::square(3)`）与方法的调用差别；一个类型可以有多个 impl 块。
//! - 自动引用/解引用：`rect.area()` 与 `(&rect).area()` 一样。
//!
//! ## 试着改改
//! 1. 删掉 `#[derive(Debug)]` 再用 `{:?}` 打印 → E0277（`Rectangle` doesn't implement `Debug`）。
//! 2. 在 `fn area(&self)` 里写 `self.width = 1;` → E0594（cannot assign to `self.width`, which is behind a `&` reference）。
//! 3. 在 `into_square(self)` 之后继续使用原来的 `rect` → E0382。
//! 4. 在 `let rect = ...` 上调用需要 `&mut self` 的 `grow` 而不写 `mut` → E0596。
//! 5. 把 `Rectangle::square(3)` 写成 `rect.square(3)` → E0599（no method named `square` found）。

fn step(n: u32, title: &str) {
    println!("\n── 步骤 {n}：{title} ──");
}

// ── 版本 1：元组。能用，但 .0 .1 谁是宽谁是高？
fn area_tuple(dimensions: (u32, u32)) -> u32 {
    dimensions.0 * dimensions.1
}

// ── 版本 2：结构体。字段有名字，意图清晰。
#[derive(Debug, Clone, PartialEq)]
struct Rectangle {
    width: u32,
    height: u32,
}

fn area_struct(rect: &Rectangle) -> u32 {
    rect.width * rect.height
}

// ── 版本 3：方法。area 属于 Rectangle，放进 impl 块。
impl Rectangle {
    /// &self：只读借用（最常见）。等价于 `self: &Self`。
    fn area(&self) -> u32 {
        self.width * self.height
    }

    /// 方法可以和字段重名。getter 惯例：不加 get_ 前缀。
    fn width(&self) -> u32 {
        self.width
    }

    /// 带更多参数的方法。
    fn can_hold(&self, other: &Rectangle) -> bool {
        self.width > other.width && self.height > other.height
    }

    /// &mut self：需要修改自身。
    fn grow(&mut self, by: u32) {
        self.width += by;
        self.height += by;
    }

    /// self：消耗自己（所有权转移）。常用于「转换」类方法，名字习惯用 into_ 开头。
    fn into_square(self) -> Rectangle {
        let side = self.width.max(self.height);
        Rectangle {
            width: side,
            height: side,
        }
    }

    /// 返回新值的链式风格（builder 风格）：拿走 self，返回修改后的 self。
    fn with_width(mut self, w: u32) -> Self {
        self.width = w;
        self
    }
}

// 关联函数（associated function）：没有 self 参数，用 `类型名::函数名` 调用。常用作构造函数。
// 同一个类型可以有多个 impl 块——在泛型/trait 约束下才真正有用，这里只是演示语法。
impl Rectangle {
    const MAX_SIDE: u32 = 10_000; // 关联常量

    fn square(size: u32) -> Self {
        Self {
            width: size,
            height: size,
        } // Self 是当前类型的别名
    }

    /// new 只是约定俗成的名字，不是关键字。
    fn new(width: u32, height: u32) -> Option<Self> {
        if width > Self::MAX_SIDE || height > Self::MAX_SIDE {
            None
        } else {
            Some(Self { width, height })
        }
    }
}

fn main() {
    println!("=== Rectangle 重构三部曲 ===");

    step(1, "版本 1：元组");
    let dims = (30, 50);
    println!("  面积 = {}（但 .0 .1 哪个是宽？）", area_tuple(dims));

    step(2, "版本 2：结构体 + 引用传参");
    let rect1 = Rectangle {
        width: 30,
        height: 50,
    };
    println!("  面积 = {}", area_struct(&rect1));

    step(3, "打印结构体：{:?} / {:#?} / dbg!");
    println!("  {{:?}}  → {rect1:?}");
    println!("  {{:#?}} →\n{rect1:#?}");
    let scale = 2;
    // dbg! 把表达式的值打印到 stderr，并原样返回（所以可以嵌在表达式里）。
    // 输出形如：[lab/src/bin/c05_rectangle_methods.rs:行:列] 30 * scale = 60
    let rect2 = Rectangle {
        width: dbg!(30 * scale),
        height: 50,
    };
    dbg!(&rect2); // 传引用：dbg!(rect2) 会把 rect2 的所有权拿走再还回来；想继续用就传引用
    println!("  （dbg! 的输出在 stderr，上面看到的 [文件:行:列] 那几行就是）");

    step(4, "版本 3：方法");
    println!("  rect1.area() = {}", rect1.area());
    println!(
        "  rect1.width() = {}，字段 rect1.width = {}（同名不冲突：带括号是方法，不带是字段）",
        rect1.width(),
        rect1.width
    );
    println!(
        "  自动引用：rect1.area() 等价于 Rectangle::area(&rect1) = {}",
        Rectangle::area(&rect1)
    );
    // C/C++ 里 obj->method() 与 obj.method() 要区分；Rust 会自动 &、&mut、* 直到类型匹配
    let boxed = Box::new(rect1.clone());
    let r = &&&boxed;
    println!("  Box / 多层引用也能直接调：{}", r.area());

    step(5, "带更多参数的方法 can_hold");
    let small = Rectangle {
        width: 10,
        height: 40,
    };
    let tall = Rectangle {
        width: 60,
        height: 45,
    };
    println!("  rect1 能装下 small？{}", rect1.can_hold(&small));
    println!("  rect1 能装下 tall？{}", rect1.can_hold(&tall));

    step(6, "&mut self：就地修改");
    let mut grow_me = Rectangle {
        width: 1,
        height: 2,
    };
    grow_me.grow(3);
    println!("  grow(3) 之后 {grow_me:?}");

    step(7, "self：消耗自己");
    let squared = grow_me.into_square(); // grow_me 之后不能再用
    println!("  into_square → {squared:?}");
    let chained = Rectangle::square(1).with_width(9);
    println!("  链式：{chained:?}");

    step(8, "关联函数 vs 方法");
    let sq = Rectangle::square(3); // 用 :: 调用，没有实例
    println!("  Rectangle::square(3) = {sq:?}");
    println!(
        "  Rectangle::new(1,2) = {:?}；超限 → {:?}",
        Rectangle::new(1, 2),
        Rectangle::new(99_999, 1)
    );
    println!("  关联常量 Rectangle::MAX_SIDE = {}", Rectangle::MAX_SIDE);
    println!("  标准库同款：String::new()、String::from()、Vec::with_capacity()，调用形式就是这个");

    step(9, "方法也是普通函数：可以用路径形式和函数指针");
    let f: fn(&Rectangle) -> u32 = Rectangle::area;
    println!("  用函数指针调用：{}", f(&sq));
    let rects = [
        Rectangle::square(2),
        Rectangle::square(5),
        Rectangle::square(3),
    ];
    let areas: Vec<u32> = rects.iter().map(Rectangle::area).collect(); // 方法当作闭包传给 map
    println!("  map(Rectangle::area) = {areas:?}");

    println!("\n=== 结束 ===");
}
