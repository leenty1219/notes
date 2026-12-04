//! # c13_closure_return_and_store：把闭包当参数、当返回值、存进结构体、存进容器
//!
//! 运行：`cargo run -p lab --bin c13_closure_return_and_store`
//!
//! 观察：
//! - 步骤 1：三种“接收闭包”的写法：`impl Fn`、泛型 `F: Fn`、`&dyn Fn`，并用 `size_of_val` 看大小。
//! - 步骤 2：三种“返回闭包”的写法：`impl Fn`、`Box<dyn Fn>`、返回 fn 指针。
//! - 步骤 3：把闭包存进结构体：泛型 `struct Button<F>` vs `Box<dyn Fn>` 字段。
//! - 步骤 4：fn 指针 `fn(i32) -> i32` vs 闭包：不捕获的闭包能转成 fn 指针，捕获的不行。
//! - 步骤 5：闭包与生命周期：返回借用了参数的闭包要 `+ '_` / `use<>` 精确控制。
//! - 步骤 6：闭包的大小：不捕获 = 0 字节；捕获几个就是几个字段的大小。
//! - 步骤 7：闭包递归：闭包不能直接调用自己；用内部 fn、`&dyn Fn` 传自己。
//!
//! ## 试着改改
//! 1. 把步骤 2 里 `make_adder` 的返回类型 `impl Fn(i32) -> i32` 的 `move` 去掉：E0373（闭包借用了局部参数 `n`）。
//! 2. 把 `pick` 改成 `fn pick(n: i32, double: bool) -> impl Fn(i32) -> i32 { if double { move |x| x * n } else { move |x| x + n } }`：
//!    E0308（两个捕获了 `n` 的闭包是两个不同类型；注意：如果两个闭包都不捕获变量，它们会被自动转成 fn 指针，反而能通过编译）。改成 `Box<dyn Fn>` 即可。
//! 3. 把步骤 4 里 `let f: fn(i32) -> i32 = |x| x + offset;` 的注释打开：E0308（捕获环境的闭包不能转成 fn 指针）。
//! 4. 步骤 7：把 `fn fib` 改成 `let fib = |n| fib(n - 1) + fib(n - 2);`：E0425（闭包体里看不到自己的名字）。

use std::mem::size_of_val;

// ---------------------------------------------------------------------------
// 步骤 1：接收闭包
// ---------------------------------------------------------------------------

/// (a) `impl Fn`：参数位置的 impl Trait，是泛型的语法糖，静态分发、单态化。
fn call_impl(f: impl Fn(i32) -> i32, x: i32) -> i32 {
    f(x)
}

/// (b) 显式泛型：和 (a) 等价，但允许写 `turbofish`、允许多个参数共用同一个 F。
fn call_generic<F>(f: F, x: i32) -> i32
where
    F: Fn(i32) -> i32,
{
    f(x)
}

/// (c) `&dyn Fn`：动态分发，只编译一份代码；调用走虚表，不会为每个闭包单态化。
fn call_dyn(f: &dyn Fn(i32) -> i32, x: i32) -> i32 {
    f(x)
}

fn step1_accept_closures() {
    println!("== 步骤 1: 接收闭包的三种写法 ==");
    let k = 10;
    let add_k = |x| x + k;
    println!("  impl Fn     : {}", call_impl(add_k, 1));
    println!("  泛型 F: Fn  : {}", call_generic(add_k, 2));
    println!("  &dyn Fn     : {}", call_dyn(&add_k, 3));
    // add_k 只捕获了 `&k`，是 Copy 的（引用是 Copy），所以上面传多次没问题。
}

// ---------------------------------------------------------------------------
// 步骤 2：返回闭包
// ---------------------------------------------------------------------------

/// 返回 `impl Fn`：调用者看不到具体类型，但编译器知道，零开销。
/// 必须 `move`：否则闭包会借用局部参数 `n`，而 `n` 在函数返回时就没了。
fn make_adder(n: i32) -> impl Fn(i32) -> i32 {
    move |x| x + n
}

/// 返回 `Box<dyn Fn>`：运行时才决定返回哪个闭包时必需（if/else 的两个分支是不同的闭包类型）。
fn pick(kind: &str) -> Box<dyn Fn(i32) -> i32> {
    match kind {
        "double" => Box::new(|x| x * 2),
        "square" => Box::new(|x| x * x),
        other => {
            let msg = other.to_string();
            Box::new(move |x| {
                println!("    未知类型 {msg:?}，原样返回");
                x
            })
        }
    }
}

/// 返回 fn 指针：只能返回“不捕获”的东西，换来的是一个固定大小、可比较的普通指针。
fn pick_fn(negate: bool) -> fn(i32) -> i32 {
    if negate { |x| -x } else { |x| x }
}

/// 返回可变状态的闭包（FnMut）：每次调用状态都会前进。
fn make_counter() -> impl FnMut() -> u32 {
    let mut count = 0;
    move || {
        count += 1;
        count
    }
}

fn step2_return_closures() {
    println!("\n== 步骤 2: 返回闭包 ==");
    let add5 = make_adder(5);
    println!("  make_adder(5)(10) = {}", add5(10));

    for kind in ["double", "square", "???"] {
        let f = pick(kind);
        println!("  pick({kind:?})(7) = {}", f(7));
    }

    println!("  pick_fn(true)(3)  = {}", pick_fn(true)(3));

    let mut c1 = make_counter();
    let mut c2 = make_counter(); // 每个计数器有自己独立的状态
    println!("  c1: {} {} {}", c1(), c1(), c1());
    println!("  c2: {}（与 c1 互不影响）", c2());
}

// ---------------------------------------------------------------------------
// 步骤 3：闭包存进结构体
// ---------------------------------------------------------------------------

/// 泛型版：每个 `Button<F>` 的 F 是具体的闭包类型，调用可内联；
/// 缺点：不同闭包的 Button 是不同类型，放不进同一个 Vec。
struct Button<F: Fn(&str)> {
    label: String,
    on_click: F,
}

impl<F: Fn(&str)> Button<F> {
    fn click(&self) {
        (self.on_click)(&self.label); // 注意括号：调用字段里的闭包要写 (self.field)(args)
    }
}

/// dyn 版：统一类型，可以放进同一个 Vec；代价是一次堆分配 + 虚调用。
struct DynButton {
    label: String,
    on_click: Box<dyn Fn(&str)>,
}

fn step3_closures_in_structs() {
    println!("\n== 步骤 3: 结构体里的闭包字段 ==");
    let prefix = String::from(">>");
    let b1 = Button {
        label: "确定".to_string(),
        on_click: |l: &str| println!("    {prefix} 点击了 {l}"),
    };
    b1.click();

    let b2 = Button {
        label: "取消".to_string(),
        on_click: |l: &str| println!("    取消按钮 {l} 被点"),
    };
    b2.click();
    // let v = vec![b1, b2]; // E0308：b1 与 b2 的 F 是两个不同的闭包类型

    let buttons = vec![
        DynButton {
            label: "A".into(),
            on_click: Box::new(|l| println!("    dyn 按钮 {l}: 打招呼")),
        },
        DynButton {
            label: "B".into(),
            on_click: Box::new(|l| println!("    dyn 按钮 {l}: 再见")),
        },
    ];
    for b in &buttons {
        (b.on_click)(&b.label);
    }
    println!(
        "  size_of_val(&b1) = {} 字节（泛型：闭包内联在结构体里：String + 捕获的 &String）",
        size_of_val(&b1)
    );
    println!(
        "  size_of_val(&buttons[0]) = {} 字节（dyn：String + 胖指针 16 字节）",
        size_of_val(&buttons[0])
    );
}

// ---------------------------------------------------------------------------
// 步骤 4：fn 指针 vs 闭包
// ---------------------------------------------------------------------------

fn double(x: i32) -> i32 {
    x * 2
}

fn apply_fn_ptr(f: fn(i32) -> i32, x: i32) -> i32 {
    f(x)
}

fn step4_fn_pointer() {
    println!("\n== 步骤 4: fn 指针 vs 闭包 ==");
    // 函数项（fn item）有自己的零大小类型，可以转成 fn 指针。
    println!(
        "  apply_fn_ptr(double, 4)       = {}",
        apply_fn_ptr(double, 4)
    );
    // 不捕获的闭包也能转。
    println!(
        "  apply_fn_ptr(|x| x + 1, 4)    = {}",
        apply_fn_ptr(|x| x + 1, 4)
    );

    // 捕获了环境就不行：
    let offset = 100;
    // let f: fn(i32) -> i32 = |x| x + offset; // E0308: expected fn pointer, found closure
    let g = |x| x + offset;
    println!("  捕获 offset 的闭包只能走泛型/dyn: {}", call_impl(g, 1));

    // fn 指针实现了 Fn/FnMut/FnOnce，所以可以传给任何要闭包的地方。
    let ptr: fn(i32) -> i32 = double;
    println!("  把 fn 指针传给 impl Fn 参数  = {}", call_impl(ptr, 21));
    println!(
        "  size_of::<fn(i32)->i32>() = {} 字节；函数项 double 的大小 = {} 字节（零大小类型）",
        size_of_val(&ptr),
        size_of_val(&double)
    );

    // 与 C 打交道（extern "C" 回调）时，只能传 fn 指针，不能传捕获的闭包。
}

// ---------------------------------------------------------------------------
// 步骤 5：闭包与生命周期
// ---------------------------------------------------------------------------

/// 返回的闭包借用了 `prefix`，所以返回类型要带上 `+ '_`（Rust 2024 里 impl Trait
/// 默认会捕获所有在作用域内的生命周期，所以其实 2024 edition 下不写也能编译；
/// 写出来是为了读者能看明白“这个闭包活不过 prefix”）。
fn prefixer<'a>(prefix: &'a str) -> impl Fn(&str) -> String + 'a {
    move |s| format!("{prefix}{s}")
}

/// 闭包参数是引用时，返回值也借用参数：Rust 的闭包签名推断有时会卡壳，
/// 显式写 `for<'a> Fn(&'a str) -> &'a str` 或者直接用 fn 项最省心。
fn apply_to_str<F>(f: F, s: &str) -> usize
where
    F: for<'a> Fn(&'a str) -> &'a str, // 高阶生命周期约束（HRTB）；写成 Fn(&str) -> &str 是它的省略形式
{
    f(s).len()
}

fn step5_lifetimes() {
    println!("\n== 步骤 5: 闭包与生命周期 ==");
    let p = String::from("[LOG] ");
    let add_prefix = prefixer(&p);
    println!("  {}", add_prefix("启动"));
    println!("  {}", add_prefix("退出"));
    // drop(p); // 取消注释 => E0505: add_prefix 仍借用着 p

    let trim_len = apply_to_str(|s| s.trim(), "  hello  ");
    println!("  去掉空白后长度 = {trim_len}");
}

// ---------------------------------------------------------------------------
// 步骤 6：闭包的大小
// ---------------------------------------------------------------------------

fn step6_closure_size() {
    println!("\n== 步骤 6: 闭包有多大 —— 就是它捕获的东西的大小 ==");
    let nothing = || 1;
    println!("  不捕获          : {} 字节", size_of_val(&nothing));

    let a = 1_u8;
    let cap_u8_ref = || a;
    println!(
        "  捕获 &u8（借用）: {} 字节（一个引用 = 8 字节）",
        size_of_val(&cap_u8_ref)
    );

    let cap_u8_move = move || a;
    println!("  move 捕获 u8    : {} 字节", size_of_val(&cap_u8_move));

    let s = String::from("hi");
    let cap_string = move || s.len();
    println!(
        "  move 捕获 String: {} 字节（String = 24 字节）",
        size_of_val(&cap_string)
    );

    let x = 1_u64;
    let y = 2_u64;
    let cap_two = move || x + y;
    println!("  move 捕获两个 u64: {} 字节", size_of_val(&cap_two));

    let boxed: Box<dyn Fn() -> i32> = Box::new(|| 1);
    println!(
        "  Box<dyn Fn>     : {} 字节（胖指针：数据指针 + 虚表指针）",
        size_of_val(&boxed)
    );
}

// ---------------------------------------------------------------------------
// 步骤 7：递归
// ---------------------------------------------------------------------------

/// 闭包没有名字可以引用自己；递归最简单的办法是写个普通 fn。
fn fib(n: u32) -> u64 {
    if n < 2 {
        n as u64
    } else {
        fib(n - 1) + fib(n - 2)
    }
}

/// 如果非要用闭包：把“自己”作为参数传进去（不动点 / Y 组合子风格）。
/// `body` 接收“递归入口 rec”和 n；`fix` 负责把入口接回 body 自己。
/// 用 `&dyn Fn` 是为了避免“闭包类型包含自己”的无限递归类型。
// 嵌套 dyn Fn 是不动点写法的本质，类型复杂是故意的。
#[allow(clippy::type_complexity)]
fn fix(body: &dyn Fn(&dyn Fn(u64) -> u64, u64) -> u64, n: u64) -> u64 {
    body(&|k| fix(body, k), n)
}

fn fact_via_fix(n: u64) -> u64 {
    fix(&|rec, n| if n <= 1 { 1 } else { n * rec(n - 1) }, n)
}

fn step7_recursion() {
    println!("\n== 步骤 7: 递归 ==");
    println!("  fib(20) = {}", fib(20));

    // 在函数里定义的内部 fn 同样可以递归，而且不会捕获环境，所以也很适合当“局部辅助函数”。
    fn sum_to(n: u32) -> u32 {
        if n == 0 { 0 } else { n + sum_to(n - 1) }
    }
    println!("  内部 fn 递归 sum_to(10) = {}", sum_to(10));
    println!("  &dyn Fn 传自己 fact(10) = {}", fact_via_fix(10));
}

fn main() {
    step1_accept_closures();
    step2_return_closures();
    step3_closures_in_structs();
    step4_fn_pointer();
    step5_lifetimes();
    step6_closure_size();
    step7_recursion();
}
