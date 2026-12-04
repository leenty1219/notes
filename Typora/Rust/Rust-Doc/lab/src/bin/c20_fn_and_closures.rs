//! # c20_fn_and_closures：函数指针 `fn`、返回闭包、`impl Fn`、`dyn Fn`
//!
//! 运行：`cargo run -p lab --bin c20_fn_and_closures`
//!
//! 观察：
//! - `fn(i32) -> i32` 是**类型**（函数指针），`Fn(i32) -> i32` 是 **trait**。fn 指针实现了 Fn/FnMut/FnOnce 全部三个。
//! - 枚举变体构造器、元组结构体构造器本身就是函数，可以直接传给 `map`。
//! - 返回闭包：`impl Fn` （静态，一种类型）与 `Box<dyn Fn>`（动态，可以返回不同闭包）。
//! - `const fn`：编译期可求值的函数。
//!
//! 试着改改：
//! 1. 写 `fn op(n: i32) -> impl Fn(i32) -> i32 { if n == 1 { move |x| x + n } else { move |x| x * n } }`：E0308（no two closures have the same type）。改成 `Box<dyn Fn>` 即可。
//!    （小坑：如果两个闭包都**不捕获**变量，它们会各自转成 fn 指针，反而能通过。）
//! 2. 把 `apply_twice(add_one, 3)` 的参数换成捕获了变量的闭包，而参数类型写成 `fn(i32)->i32`：E0308。
//! 3. 去掉 `make_counter` 返回闭包里的 `move`：E0373。

#[derive(Debug)]
#[allow(dead_code)] // 字段只被 Debug 读取，rustc 不算
enum Status {
    Value(u32),
    Stop,
}
#[derive(Debug)]
#[allow(dead_code)]
struct Meters(f64);

fn add_one(x: i32) -> i32 {
    x + 1
}
fn apply_twice(f: fn(i32) -> i32, x: i32) -> i32 {
    f(f(x))
}
fn apply_gen<F: Fn(i32) -> i32>(f: F, x: i32) -> i32 {
    f(x)
}

// 返回闭包：impl Fn（一种具体类型）
fn make_adder(n: i32) -> impl Fn(i32) -> i32 {
    move |x| x + n
}
// 返回闭包：Box<dyn Fn>（可根据运行时条件返回不同闭包）
fn make_op(name: &str) -> Box<dyn Fn(i32, i32) -> i32> {
    match name {
        "add" => Box::new(|a, b| a + b),
        "mul" => Box::new(|a, b| a * b),
        _ => Box::new(|_, _| 0),
    }
}
// 有状态闭包：FnMut
fn make_counter() -> impl FnMut() -> u32 {
    let mut c = 0;
    move || {
        c += 1;
        c
    }
}
// 函数返回函数指针（无捕获）
fn pick(neg: bool) -> fn(i32) -> i32 {
    fn negate(x: i32) -> i32 {
        -x
    }
    if neg { negate } else { add_one }
}

const fn square(n: u32) -> u32 {
    n * n
}
const SQ: u32 = square(12); // 编译期计算
static TABLE: [u32; 4] = [square(1), square(2), square(3), square(4)];

fn main() {
    println!("== 1. fn 指针 ==");
    println!("  apply_twice(add_one, 3) = {}", apply_twice(add_one, 3));
    println!("  apply_gen(|x| x*10, 3) = {}", apply_gen(|x| x * 10, 3));
    // 不捕获环境的闭包可以自动转成 fn 指针
    println!("  apply_twice(|x| x*2, 3) = {}", apply_twice(|x| x * 2, 3));
    println!("  pick: {} {}", pick(true)(5), pick(false)(5));

    println!("== 2. 构造器当函数 ==");
    let v: Vec<Status> = (1..=3).map(Status::Value).collect();
    println!("  {v:?}");
    let m: Vec<Meters> = [1.5, 2.5].into_iter().map(Meters).collect();
    println!("  {m:?}");
    let strs: Vec<String> = [1, 2].iter().map(ToString::to_string).collect();
    println!("  {strs:?}");

    println!("== 3. 返回闭包 ==");
    let add5 = make_adder(5);
    println!("  add5(1) = {}", add5(1));
    println!(
        "  add:{} mul:{} other:{}",
        make_op("add")(3, 4),
        make_op("mul")(3, 4),
        make_op("?")(3, 4)
    );
    let mut c = make_counter();
    println!("  counter: {} {} {}", c(), c(), c());

    println!("== 4. 把闭包存进集合 ==");
    type NamedOp<'a> = (&'a str, Box<dyn Fn(i32) -> i32>);
    let ops: Vec<NamedOp> = vec![
        ("加一", Box::new(add_one)),
        ("平方", Box::new(|x| x * x)),
        ("加5", Box::new(make_adder(5))),
    ];
    for (n, f) in &ops {
        println!("  {n}(6) = {}", f(6));
    }

    println!("== 5. const fn ==");
    println!("  SQ = {SQ}, TABLE = {TABLE:?}");
    const _: () = assert!(square(3) == 9); // 编译期断言
}
