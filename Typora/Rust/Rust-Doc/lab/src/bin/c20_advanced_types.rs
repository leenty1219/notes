//! # c20_advanced_types：newtype / 类型别名 / never 类型 `!` / 动态大小类型（DST）
//!
//! 运行：`cargo run -p lab --bin c20_advanced_types`
//!
//! 观察：
//! - newtype 是**新类型**（编译器区分、可加方法/实现 trait）；`type` 别名只是**同义词**。
//! - `!`（never）：`continue` / `panic!` / `loop {}` / `process::exit` 的类型，能强转成任何类型，
//!   所以 `let n: u32 = match s.parse() { Ok(n) => n, Err(_) => continue };` 才合法。
//! - DST：`str`、`[T]`、`dyn Trait` 没有编译期大小，只能放在指针后面（`&str`、`Box<[T]>`、`Rc<str>`）。
//! - `?Sized`：泛型默认要求 `T: Sized`，想接受 `str`/`[T]` 要写 `T: ?Sized`。
//!
//! 试着改改：
//! 1. 写 `let s: str = *"abc";`：E0277（大小未知）。
//! 2. 把 `print_it<T: ?Sized>` 的 `?Sized` 去掉，传 `"hi"`（`str`）：E0277。
//! 3. 把 `lookup_user(UserId(7))` 改成 `lookup_user(OrderId(7))`：E0308（newtype 区分类型）；再把两者改成 `type UserId = u64; type OrderId = u64;` 就通过了——别名不提供类型安全。
//! 4. 在 `Thunk` 别名里把 `Send` 去掉，再试着 `thread::spawn`：E0277。

use std::fmt::Debug;
use std::rc::Rc;

// ===== 1. newtype vs type =====
struct UserId(u64);
struct OrderId(u64);
fn lookup_user(id: UserId) -> String {
    format!("user#{}", id.0)
}

type Km = f64; // 别名：Km 和 f64 完全等同
type Thunk = Box<dyn Fn() -> String + Send + 'static>; // 长类型起短名
type Res<T> = std::result::Result<T, std::num::ParseIntError>; // io::Result<T> 就是这么来的

fn make_thunk(s: &str) -> Thunk {
    let s = s.to_string();
    Box::new(move || format!("thunk({s})"))
}

fn parse(s: &str) -> Res<i32> {
    s.parse()
}

// ===== 2. never =====
fn bar() -> ! {
    panic!("永远不返回")
}
fn parse_or_skip(items: &[&str]) -> Vec<u32> {
    let mut out = vec![];
    for s in items {
        let n: u32 = match s.parse() {
            Ok(n) => n,
            Err(_) => continue, // continue 的类型是 `!`，能强转成 u32
        };
        out.push(n);
    }
    out
}
fn first_or_die(v: &[i32]) -> i32 {
    match v.first() {
        Some(x) => *x,
        None => bar(), // 分支类型 i32 与 `!` 统一为 i32
    }
}
// 稳定版里能写出 `!` 的地方：Result<T, Infallible> 是常用替身
fn never_fails() -> Result<u8, std::convert::Infallible> {
    Ok(7)
}

// ===== 3. DST / ?Sized =====
fn print_it<T: ?Sized + Debug>(t: &T) {
    println!("  {t:?}（size_of_val = {}）", size_of_val(t));
}

fn main() {
    println!("== 1. newtype 与 type ==");
    println!("  {}", lookup_user(UserId(7)));
    // lookup_user(OrderId(7)); // E0308：newtype 让你不会把 OrderId 传给 UserId
    let _ = OrderId(1).0;
    let d: Km = 3.5;
    let plain: f64 = d; // 别名没有类型安全可言
    println!("  Km 别名 = {plain}");
    println!("  thunk -> {}", make_thunk("x")());
    println!(
        "  parse(\"12\") = {:?}, parse(\"zz\") = {:?}",
        parse("12"),
        parse("zz").is_err()
    );

    println!("== 2. never 类型 ==");
    println!("  parse_or_skip -> {:?}", parse_or_skip(&["1", "x", "3"]));
    println!("  first_or_die(&[5]) = {}", first_or_die(&[5]));
    let Ok(v) = never_fails(); // Infallible 没有值，所以 Err 分支不存在：这个 let 是不可反驳的
    println!("  Infallible 的 let 解构 = {v}");
    let r = std::panic::catch_unwind(|| first_or_die(&[]));
    println!("  first_or_die(&[]) panic 了吗？ {}", r.is_err());

    println!("== 3. DST ==");
    print_it("hello"); // T = str
    print_it(&[1, 2, 3][..]); // T = [i32]
    print_it(&42u64); // T = u64
    let rc: Rc<str> = Rc::from("shared str");
    println!(
        "  Rc<str> = {rc}，Rc<str> 是胖指针: {} 字节",
        size_of::<Rc<str>>()
    );
    let bs: Box<[i32]> = vec![1, 2, 3].into_boxed_slice();
    println!("  Box<[i32]> = {bs:?}，{} 字节", size_of::<Box<[i32]>>());
}
