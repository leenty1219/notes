//! # c13_closure_fn_traits：Fn / FnMut / FnOnce 到底怎么分
//!
//! 运行：`cargo run -p lab --bin c13_closure_fn_traits`
//!
//! 观察：
//! - 步骤 1：同样是闭包，因为“闭包体怎么用捕获的变量”不同，分别实现 `Fn` / `FnMut` / `FnOnce`。
//!   用三个 `fn call_xxx<F: Trait>` 做“编译期探测”：能通过编译就说明实现了。
//! - 步骤 2：`unwrap_or_else` 要求 `FnOnce`，所以三类闭包都能传。
//! - 步骤 3：官方 `sort_by_key` + Rectangle：`FnMut` 闭包可以统计比较次数。
//! - 步骤 4：自己写“接受 FnOnce/FnMut/Fn”的函数，体会调用次数的约束。
//! - 步骤 5：`Fn` 是 `FnMut` 的子集，`FnMut` 是 `FnOnce` 的子集（继承关系）。
//! - 步骤 6：把函数名直接当闭包用（`Vec::new`、`String::from`、`Some`）。
//!
//! ## 试着改改
//! 1. 取消注释步骤 3 里“moves_value_out”那段：E0507（不能从 `FnMut` 闭包里把捕获的值移出去）。
//! 2. 取消注释步骤 1 里的 `call_fn(&counter_closure)`：E0525（闭包只实现 `FnMut`，却要求 `Fn`）。
//! 3. 在步骤 4 里对 `run_once` 的参数调用两次 `f()`：E0382（`f` 已经被第一次调用消耗）。
//! 4. 把步骤 1 的 `let mut counter_closure` 去掉 `mut`：E0596。

// ---------------------------------------------------------------------------
// 编译期探测：参数的 trait 约束就是“门槛”
// ---------------------------------------------------------------------------

/// 要求 `Fn`：只读捕获，可无限次、可并发调用。
fn call_fn<F: Fn() -> String>(f: F) -> String {
    f()
}

/// 要求 `FnMut`：可能改动捕获物，需要 `&mut` 调用；注意参数本身要声明为 `mut f`。
fn call_fn_mut<F: FnMut() -> String>(mut f: F) -> String {
    f()
}

/// 要求 `FnOnce`：最宽松——什么闭包都能传，但内部只能调用一次。
fn call_fn_once<F: FnOnce() -> String>(f: F) -> String {
    f()
}

/// 以引用方式传入：`&F` 当 `F: Fn` 时自己也是 `Fn`；`&mut F` 当 `F: FnMut` 时自己是 `FnMut`。
fn call_fn_twice<F: Fn() -> String>(f: &F) -> String {
    format!("{} + {}", f(), f())
}

// `&read_only` 在这里是刻意的：演示 `&F` 本身也实现 Fn/FnMut/FnOnce；clippy 会建议去掉 &。
#[allow(clippy::needless_borrows_for_generic_args)]
fn step1_three_kinds() {
    println!("== 步骤 1: 同一份“门槛”，三种闭包 ==");

    // ---- 只读捕获 => Fn（也自动是 FnMut、FnOnce）
    let name = String::from("alice");
    let read_only = || format!("hello {name}");
    println!("  read_only 作为 Fn      : {}", call_fn(&read_only));
    println!("  read_only 作为 FnMut   : {}", call_fn_mut(&read_only));
    println!("  read_only 作为 FnOnce  : {}", call_fn_once(&read_only));
    println!("  read_only 还能直接调用  : {}", read_only());

    // ---- 修改捕获物 => FnMut（也是 FnOnce，但不是 Fn）
    let mut counter = 0;
    let mut counter_closure = || {
        counter += 1;
        format!("计数 {counter}")
    };
    println!(
        "  counter_closure 作为 FnMut : {}",
        call_fn_mut(&mut counter_closure)
    );
    println!(
        "  再次作为 FnMut             : {}",
        call_fn_mut(&mut counter_closure)
    );
    // call_fn(&counter_closure); // 取消注释 => E0525: expected a closure that implements `Fn`, but this closure only implements `FnMut`
    println!(
        "  作为 FnOnce（消耗它）      : {}",
        call_fn_once(counter_closure)
    );
    println!("  闭包释放后 counter = {counter}");

    // ---- 把捕获的值移出去 => 只有 FnOnce
    let token = String::from("一次性令牌");
    let moves_value_out = move || token; // 返回 token 本身 = 把所有权交给调用者
    // call_fn(moves_value_out);     // E0525：只实现了 FnOnce
    // call_fn_mut(moves_value_out); // E0525：只实现了 FnOnce
    println!(
        "  moves_value_out 作为 FnOnce: {}",
        call_fn_once(moves_value_out)
    );
    // call_fn_once(moves_value_out); // 取消注释 => E0382: use of moved value

    // ---- 不捕获任何东西 => Fn（外加可以转 fn 指针）
    let nothing = || String::from("我什么都不捕获");
    println!("  nothing: {}", call_fn_twice(&nothing));

    // ---- move 并不改变“实现了哪个 trait”：只看闭包体怎么用，不看怎么捕获。
    let owned = String::from("move 但只读");
    let moved_but_read_only = move || format!("{owned}!");
    println!(
        "  move + 只读体 依然是 Fn: {}",
        call_fn_twice(&moved_but_read_only)
    );
}

// ---------------------------------------------------------------------------
// 步骤 2：unwrap_or_else 要 FnOnce
// ---------------------------------------------------------------------------

// 刻意对字面量 None 调 unwrap_or_else，只为演示闭包约束；clippy 认为不必要。
#[allow(
    clippy::unnecessary_lazy_evaluations,
    clippy::unwrap_or_default,
    clippy::unnecessary_literal_unwrap
)]
fn step2_unwrap_or_else() {
    println!("\n== 步骤 2: Option::unwrap_or_else 的约束是 FnOnce ==");
    let none: Option<String> = None;

    // 闭包移动捕获值并返回：只实现 FnOnce，但 unwrap_or_else 只调用一次，所以可以。
    let fallback = String::from("默认值（被移出闭包）");
    let v = none.clone().unwrap_or_else(move || fallback);
    println!("  FnOnce 闭包: {v}");

    // 函数名当闭包：官方提示的 unwrap_or_else(Vec::new)
    let no_list: Option<Vec<i32>> = None;
    let v: Vec<i32> = no_list.unwrap_or_else(Vec::new);
    println!("  unwrap_or_else(Vec::new) => {v:?}");

    // 对比 unwrap_or：参数是“急切求值”的值，哪怕用不上也会先算出来。
    fn expensive(tag: &str) -> String {
        println!("    expensive({tag}) 被执行");
        tag.to_uppercase()
    }
    let some = Some(String::from("有值"));
    println!("  unwrap_or(expensive(..))      —— 即使是 Some 也会执行：");
    let _ = some.clone().unwrap_or(expensive("eager"));
    println!("  unwrap_or_else(|| expensive(..)) —— Some 时不会执行：");
    let _ = some.unwrap_or_else(|| expensive("lazy"));
}

// ---------------------------------------------------------------------------
// 步骤 3：sort_by_key + Rectangle（官方 Listing 13-7 / 13-9）
// ---------------------------------------------------------------------------

#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

fn step3_sort_by_key() {
    println!("\n== 步骤 3: sort_by_key 要 FnMut（会多次调用闭包） ==");
    let mut list = [
        Rectangle {
            width: 10,
            height: 1,
        },
        Rectangle {
            width: 3,
            height: 5,
        },
        Rectangle {
            width: 7,
            height: 12,
        },
    ];

    let mut num_sort_operations = 0;
    list.sort_by_key(|r| {
        num_sort_operations += 1; // 修改捕获的计数器 => 闭包是 FnMut，满足约束
        r.width
    });
    println!("  按 width 排序后: {list:?}");
    println!("  闭包总共被调用了 {num_sort_operations} 次（比较次数随实现而变，别依赖它）");

    // 官方反例（Listing 13-8）：把捕获的 String 移出去 => 闭包只是 FnOnce => E0507
    //
    // let mut sort_operations = vec![];
    // let value = String::from("closure called");
    // list.sort_by_key(|r| {
    //     sort_operations.push(value); // value 被移出闭包
    //     r.width
    // });
    //
    // 修复思路：别移动，改成 push(value.clone())，或者像上面那样用计数器。
    let mut log: Vec<String> = Vec::new();
    let value = String::from("closure called");
    list.sort_by_key(|r| {
        log.push(value.clone()); // clone 之后闭包不再移出 value => 依然是 FnMut
        r.height
    });
    println!("  按 height 再排: {:?}，日志条数 {}", list, log.len());
}

// ---------------------------------------------------------------------------
// 步骤 4：自己写接收闭包的函数
// ---------------------------------------------------------------------------

/// 只会调用一次 => 约束写 FnOnce，调用方最自由。
fn run_once<F: FnOnce() -> String>(f: F) -> String {
    f() // 再写一次 f() 会 E0382
}

/// 要调用若干次 => FnMut；调用方的闭包可以带状态。
fn run_n_times<F: FnMut() -> u32>(n: usize, mut f: F) -> Vec<u32> {
    (0..n).map(|_| f()).collect()
}

/// 要多次调用且不允许有副作用（比如要给多个线程共享）=> Fn。
fn run_pure<F: Fn(u32) -> u32>(f: F, xs: &[u32]) -> Vec<u32> {
    xs.iter().map(|&x| f(x)).collect()
}

fn step4_own_functions() {
    println!("\n== 步骤 4: 约束选得越宽松，调用者越自由 ==");

    let owned = String::from("owned data");
    println!("  run_once(移出所有权): {}", run_once(move || owned));

    let mut state = 1;
    let v = run_n_times(5, || {
        state *= 2;
        state
    });
    println!("  run_n_times 带状态闭包: {v:?}，之后 state = {state}");

    let k = 3;
    println!("  run_pure: {:?}", run_pure(|x| x * k, &[1, 2, 3]));
}

// ---------------------------------------------------------------------------
// 步骤 5：继承关系 Fn: FnMut: FnOnce
// ---------------------------------------------------------------------------

// 标准库里的真实声明（简化）：
//   trait FnOnce<Args> { type Output; fn call_once(self, args: Args) -> Self::Output; }
//   trait FnMut<Args>: FnOnce<Args> { fn call_mut(&mut self, args: Args) -> Self::Output; }
//   trait Fn<Args>: FnMut<Args>     { fn call(&self, args: Args) -> Self::Output; }
// 所以：实现 Fn 的一定实现 FnMut 和 FnOnce；反过来不成立。
// 三个方法的 self 分别是 self / &mut self / &self，这正是“调用时借走多少”的区别。

fn want_fn_mut<F: FnMut()>(mut f: F) {
    f();
}
fn want_fn_once<F: FnOnce()>(f: F) {
    f();
}
fn pass_fn_down<F: Fn()>(f: F) {
    // 在要求 Fn 的函数里，可以把 f 继续传给要求 FnMut / FnOnce 的函数（但要注意所有权）。
    want_fn_mut(&f); // &F 也实现 FnMut
    want_fn_once(&f);
    want_fn_once(f);
}

fn step5_hierarchy() {
    println!("\n== 步骤 5: Fn ⊂ FnMut ⊂ FnOnce ==");
    pass_fn_down(|| println!("  这个 Fn 闭包被当作 FnMut、FnOnce 各用了一次，共三次"));
}

// ---------------------------------------------------------------------------
// 步骤 6：函数名当闭包
// ---------------------------------------------------------------------------

#[derive(Debug)]
enum Shape {
    Circle(f64),
}

fn step6_fn_items_as_closures() {
    println!("\n== 步骤 6: 函数项 / 构造器也实现了 Fn ==");
    let words = ["a", "bb", "ccc"];

    let owned: Vec<String> = words.iter().copied().map(String::from).collect();
    println!("  .map(String::from)      => {owned:?}");

    let wrapped: Vec<Option<i32>> = [1, 2, 3].into_iter().map(Some).collect();
    println!("  .map(Some)              => {wrapped:?}");

    let shapes: Vec<Shape> = [1.0, 2.5].into_iter().map(Shape::Circle).collect();
    println!("  .map(Shape::Circle)     => {shapes:?}");
    let areas: Vec<f64> = shapes
        .iter()
        .map(|Shape::Circle(r)| std::f64::consts::PI * r * r)
        .collect();
    println!("  面积（读取枚举字段）      => {areas:.2?}");

    let lens: Vec<usize> = owned.iter().map(String::len).collect();
    println!("  .map(String::len)       => {lens:?}");

    let n: Vec<i32> = ["1", "2", "x"]
        .iter()
        .filter_map(|s| s.parse().ok())
        .collect();
    println!("  filter_map(parse.ok)    => {n:?}");

    let total: i32 = [-3, 4, -5].into_iter().map(i32::abs).sum();
    println!("  .map(i32::abs).sum()    => {total}");
}

fn main() {
    step1_three_kinds();
    step2_unwrap_or_else();
    step3_sort_by_key();
    step4_own_functions();
    step5_hierarchy();
    step6_fn_items_as_closures();
}
