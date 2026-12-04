//! # c13_closure_basics：闭包的写法、类型推断、三种捕获方式、`move`
//!
//! 运行：`cargo run -p lab --bin c13_closure_basics`
//!
//! 观察：
//! - 步骤 1：官方的 T 恤赠品例子，`unwrap_or_else(|| self.most_stocked())` 里闭包捕获了 `&self`。
//! - 步骤 2：同一个逻辑的 4 种写法（fn / 全标注闭包 / 省略标注 / 省略花括号）。
//! - 步骤 3：闭包的类型一旦被第一次调用“定型”，就不能换类型（见下面“试着改改”第 1 条）。
//! - 步骤 4：三种捕获方式（不可变借用 / 可变借用 / 所有权），每一步都打印 `list` 的状态。
//! - 步骤 5：`move` 强制拿走所有权；`Copy` 类型被 move 之后外面依然可用（因为拷贝了一份）。
//! - 步骤 6：闭包本身也是值：可以放进变量、`Vec`、作为参数传递。
//!
//! ## 试着改改
//! 1. 在步骤 3 取消注释 `example_closure(5)`：E0308（闭包参数类型已被第一次调用锁定为 `String`）。
//! 2. 在步骤 4 的 `borrows_mutably` 定义和调用之间插入 `println!("{list:?}")`：
//!    E0502（可变借用期间不能再不可变借用）。
//! 3. 删掉步骤 5 线程闭包前的 `move`：E0373（闭包可能活得比 `list` 久）。
//! 4. 在步骤 5 的 `move` 闭包之后再使用 `owned_list`：E0382（值已被移动进闭包）。
//! 5. 把步骤 4 里 `let mut borrows_mutably` 的 `mut` 删掉：E0596（调用 FnMut 闭包需要 `mut` 绑定）。

use std::thread;

// ---------------------------------------------------------------------------
// 步骤 1：官方例子（Listing 13-1）
// ---------------------------------------------------------------------------

#[derive(Debug, PartialEq, Copy, Clone)]
enum ShirtColor {
    Red,
    Blue,
}

struct Inventory {
    shirts: Vec<ShirtColor>,
}

impl Inventory {
    /// 用户有偏好就用偏好；没有就送库存最多的颜色。
    /// `unwrap_or_else` 接收一个闭包：只有 `None` 时才会被调用（惰性求值）。
    /// 闭包 `|| self.most_stocked()` 捕获了 `&self`（不可变借用）。
    fn giveaway(&self, user_preference: Option<ShirtColor>) -> ShirtColor {
        user_preference.unwrap_or_else(|| self.most_stocked())
    }

    fn most_stocked(&self) -> ShirtColor {
        println!("    (most_stocked 被调用了：正在数库存)");
        let mut num_red = 0;
        let mut num_blue = 0;
        for color in &self.shirts {
            match color {
                ShirtColor::Red => num_red += 1,
                ShirtColor::Blue => num_blue += 1,
            }
        }
        if num_red > num_blue {
            ShirtColor::Red
        } else {
            ShirtColor::Blue
        }
    }
}

fn step1_shirt_giveaway() {
    println!("== 步骤 1: T 恤赠品（unwrap_or_else + 捕获 &self）==");
    let store = Inventory {
        shirts: vec![ShirtColor::Blue, ShirtColor::Red, ShirtColor::Blue],
    };

    let pref1 = Some(ShirtColor::Red);
    println!("  用户偏好 {pref1:?}，开始发放：");
    let got1 = store.giveaway(pref1);
    println!("  -> 得到 {got1:?}（注意上面没有打印“most_stocked 被调用”，闭包没被执行）");

    let pref2 = None;
    println!("  用户偏好 {pref2:?}，开始发放：");
    let got2 = store.giveaway(pref2);
    println!("  -> 得到 {got2:?}（这次闭包被调用了）");
}

// ---------------------------------------------------------------------------
// 步骤 2：函数 vs 闭包的语法对照（官方 add_one_v1..v4）
// ---------------------------------------------------------------------------

fn add_one_v1(x: u32) -> u32 {
    x + 1
}

fn step2_syntax_variants() {
    println!("\n== 步骤 2: 同一件事的四种写法 ==");
    let add_one_v2 = |x: u32| -> u32 { x + 1 }; // 全部标注
    let add_one_v3 = |x| x + 1; // 省略标注，靠下面的调用推断出 u32
    let add_one_v4 = |x| x + 1; // 单表达式可省略花括号（v3/v4 其实是同一种）
    println!("  v1 fn      : {}", add_one_v1(1));
    println!("  v2 标注闭包: {}", add_one_v2(1));
    println!("  v3 省略标注: {}", add_one_v3(1_u32));
    println!("  v4 省略花括号: {}", add_one_v4(1_u32));

    // 多语句闭包必须有花括号；最后一个表达式（无分号）是返回值。
    let describe = |n: i32| {
        let kind = if n % 2 == 0 { "偶数" } else { "奇数" };
        format!("{n} 是{kind}")
    };
    println!("  多语句闭包  : {}", describe(7));

    // 没有参数时是 `||`（两根竖线挨着）。
    let answer = || 42;
    println!("  无参闭包    : {}", answer());
}

// ---------------------------------------------------------------------------
// 步骤 3：类型一旦锁定就不能换
// ---------------------------------------------------------------------------

fn step3_type_locked_in() {
    println!("\n== 步骤 3: 闭包类型被第一次调用“定型” ==");
    let example_closure = |x| x;
    let s = example_closure(String::from("hello"));
    println!("  第一次调用传 String，得到 {s:?}；此后 x 的类型就是 String");
    // let n = example_closure(5); // 取消注释 => E0308: expected `String`, found integer

    // 对比：泛型函数每次调用都可以用不同类型，因为它是“模板”，闭包不是。
    fn identity<T>(x: T) -> T {
        x
    }
    println!(
        "  泛型 fn 可以随便换类型: {} / {}",
        identity("hi"),
        identity(5)
    );
}

// ---------------------------------------------------------------------------
// 步骤 4：三种捕获方式
// ---------------------------------------------------------------------------

fn step4_capture_modes() {
    println!("\n== 步骤 4: 捕获方式 —— 由闭包体“怎么用变量”决定 ==");

    // (a) 只读 => 不可变借用。可以同时存在多个不可变借用，所以外面照常能读。
    let list = vec![1, 2, 3];
    println!("  (a) 定义前: {list:?}");
    let only_borrows = || println!("      闭包里: {list:?}");
    println!("  (a) 定义后、调用前: {list:?}");
    only_borrows();
    println!("  (a) 调用后: {list:?}");

    // (b) 修改 => 可变借用。闭包定义到最后一次使用之间，外面不能碰 list。
    let mut list = vec![1, 2, 3];
    println!("  (b) 定义前: {list:?}");
    let mut borrows_mutably = || list.push(7); // 调用 FnMut 闭包需要闭包变量本身是 mut
    borrows_mutably();
    borrows_mutably(); // 可以多次调用
    println!("  (b) 调用两次后: {list:?}");

    // (c) 消耗（移走）=> 捕获所有权。drop(x) 需要拥有 x。
    let owned = String::from("我会被闭包吃掉");
    let consume = || drop(owned); // owned 被 move 进闭包，闭包只能调用一次（FnOnce）
    consume();
    // consume(); // 取消注释 => E0382: use of moved value: `consume`
    // println!("{owned}"); // 取消注释 => E0382: borrow of moved value: `owned`
    println!("  (c) owned 已经被闭包吃掉并 drop 了");
}

// ---------------------------------------------------------------------------
// 步骤 5：move 关键字
// ---------------------------------------------------------------------------

fn step5_move_keyword() {
    println!("\n== 步骤 5: move —— 强制把用到的变量搬进闭包 ==");

    // 线程场景：新线程可能比当前函数活得久，所以闭包必须“拥有”数据。
    let owned_list = vec![1, 2, 3];
    println!("  主线程: 定义闭包前 {owned_list:?}");
    thread::spawn(move || println!("  子线程: {owned_list:?}"))
        .join()
        .unwrap();
    // println!("{owned_list:?}"); // 取消注释 => E0382: borrow of moved value

    // Copy 类型：move 只是拷贝一份，外面还能继续用，而且两边互不影响。
    let mut counter = 10_i32;
    let mut inc = move || {
        counter += 1; // 修改的是闭包里的那份拷贝
        counter
    };
    println!("  闭包第 1 次调用: {}", inc());
    println!("  闭包第 2 次调用: {}", inc());
    println!("  外面的 counter 依然是 {counter}（闭包里改的是自己的拷贝）");

    // 不用 move：闭包借用 counter，修改会反映到外面。
    let mut counter2 = 10_i32;
    let mut inc2 = || {
        counter2 += 1;
    };
    inc2();
    inc2();
    println!("  不用 move 时外面的 counter2 变成了 {counter2}");

    // move 经常配合 “clone 一份再 move” 来保留原值。
    let name = String::from("Ferris");
    let name_for_closure = name.clone();
    let greet = move || format!("你好，{name_for_closure}");
    println!("  {}，原变量 name 仍可用: {name}", greet());
}

// ---------------------------------------------------------------------------
// 步骤 6：闭包是一等公民
// ---------------------------------------------------------------------------

/// 接收任意“把 i32 变成 i32”的闭包，调用两次。
fn apply_twice(f: impl Fn(i32) -> i32, x: i32) -> i32 {
    f(f(x))
}

fn step6_closures_are_values() {
    println!("\n== 步骤 6: 闭包是值 —— 存变量、传参数 ==");
    let offset = 100;
    let add_offset = |x| x + offset; // 捕获 offset（借用）
    println!(
        "  apply_twice(add_offset, 1) = {}",
        apply_twice(add_offset, 1)
    );
    println!(
        "  apply_twice(|x| x * x, 3) = {}",
        apply_twice(|x| x * x, 3)
    );

    // 每个闭包都有自己独一无二的匿名类型，所以 Vec 里直接放两个不同闭包会类型不匹配；
    // 要放进同一个容器需要 `Box<dyn Fn>`（详见 c13_closure_return_and_store）。
    // 带名字的 fn 指针对：用类型别名让复杂类型好读（clippy::type_complexity）
    type NamedOp = (&'static str, fn(i32) -> i32);
    let ops: Vec<NamedOp> = vec![
        ("加一", |x| x + 1), // 不捕获环境的闭包可以自动转成 fn 指针
        ("翻倍", |x| x * 2),
    ];
    for (name, op) in &ops {
        println!("  {name}(10) = {}", op(10));
    }
}

fn main() {
    step1_shirt_giveaway();
    step2_syntax_variants();
    step3_type_locked_in();
    step4_capture_modes();
    step5_move_keyword();
    step6_closures_are_values();
}
