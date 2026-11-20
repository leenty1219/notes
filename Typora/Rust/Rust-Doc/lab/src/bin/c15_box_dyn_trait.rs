//! # c15_box_dyn_trait：`Box<dyn Trait>`、胖指针、`Box::leak`、`Box<[T]>` 与 `Box<str>`
//!
//! 运行：`cargo run -p lab --bin c15_box_dyn_trait`
//!
//! ## 观察什么
//! - `Vec<Box<dyn Shape>>`：一个容器装下不同具体类型，调用时走动态分发（vtable）。
//! - `size_of::<&dyn Trait>()`、`size_of::<Box<dyn Trait>>()` 是 16 字节（数据指针 + vtable 指针）；
//!   `Box<i32>` 是 8 字节。切片 / `str` 的胖指针则是「指针 + 长度」。
//! - `Box<dyn Trait>` 释放时，会通过 vtable 找到正确的 `Drop`，释放的是真实类型。
//! - `Box::leak`：故意泄漏，换来一个 `&'static mut T`（常见于「全局配置只初始化一次」）。
//! - `Box<[T]>` / `Box<str>`：比 `Vec` / `String` 少一个 capacity 字段，表示「不会再增长」。
//! - `Box<dyn Fn(i32) -> i32>`：把不同闭包装进同一个 Vec。
//! - `Box<dyn Error>`：能装下任何错误，配合 `?` 使用。
//!
//! ## 试着改改
//! 1. 给 `trait Shape` 添加一个泛型方法 `fn scale<T>(&self, t: T)` → 用 `Box<dyn Shape>` 的地方报 E0038（trait 不是 dyn 兼容的）；
//!    给它加上 `where Self: Sized` 就恢复了。
//! 2. 去掉 `Vec<Box<dyn Shape>>` 里的 `Box`，写成 `Vec<dyn Shape>` → E0277（Sized 未满足）。
//! 3. 把步骤 4 的 `Box::leak` 换成普通 `Box::new`，让引用逃出函数 → E0515 / E0597（返回了局部数据的引用）。
//! 4. 让 `Shape` 继承 `Clone`（`trait Shape: Clone`）→ E0038（Clone 要求 Sized，不是 dyn 兼容）。

use std::error::Error;
use std::fmt::Debug;
use std::mem::size_of;

fn step(n: u32, title: &str) {
    println!("\n── [{n}] {title} ──");
}

trait Shape {
    fn area(&self) -> f64;
    fn name(&self) -> String;
}

struct Circle(f64);
struct Rect(f64, f64);
struct Unit; // 零大小类型，也能做 trait 对象

impl Shape for Circle {
    fn area(&self) -> f64 {
        std::f64::consts::PI * self.0 * self.0
    }
    fn name(&self) -> String {
        "圆".into()
    }
}
impl Shape for Rect {
    fn area(&self) -> f64 {
        self.0 * self.1
    }
    fn name(&self) -> String {
        "矩形".into()
    }
}
impl Shape for Unit {
    fn area(&self) -> f64 {
        1.0
    }
    fn name(&self) -> String {
        "单位方块".into()
    }
}

// 让 Drop 通过 vtable 派发时可见
impl Drop for Circle {
    fn drop(&mut self) {
        println!("    （drop）圆 r={}", self.0);
    }
}
impl Drop for Rect {
    fn drop(&mut self) {
        println!("    （drop）矩形 {}x{}", self.0, self.1);
    }
}

/// 工厂函数：返回类型在编译期不确定，只能返回 Box<dyn Trait>（或 enum / impl Trait 单一类型）
fn make_shape(kind: &str) -> Box<dyn Shape> {
    match kind {
        "circle" => Box::new(Circle(1.0)),
        "rect" => Box::new(Rect(2.0, 3.0)),
        _ => Box::new(Unit),
    }
}

/// 一个返回 `&'static mut` 的函数：把配置泄漏出去，换来 'static 的生命周期。
fn leak_config(name: &str) -> &'static mut Vec<String> {
    let boxed = Box::new(vec![format!("config:{name}")]);
    Box::leak(boxed)
}

/// Box<dyn Error> 可以装任何实现了 Error 的类型；? 会自动把具体错误转成 Box<dyn Error>。
fn parse_and_double(s: &str) -> Result<i32, Box<dyn Error>> {
    let n: i32 = s.trim().parse()?; // ParseIntError → Box<dyn Error>
    if n > 1000 {
        return Err("数字太大".into()); // &str → Box<dyn Error>
    }
    Ok(n * 2)
}

fn main() {
    step(1, "Vec<Box<dyn Shape>>：一个容器装多种类型");
    let shapes: Vec<Box<dyn Shape>> = vec![
        make_shape("circle"),
        make_shape("rect"),
        make_shape("other"),
    ];
    for s in &shapes {
        println!("    {}：面积 {:.2}", s.name(), s.area());
    }
    let total: f64 = shapes.iter().map(|s| s.area()).sum();
    println!("    总面积 = {total:.2}");

    step(2, "胖指针的大小");
    println!(
        "    Box<i32>            = {} 字节（瘦指针）",
        size_of::<Box<i32>>()
    );
    println!(
        "    Box<dyn Shape>      = {} 字节（数据指针 + vtable 指针）",
        size_of::<Box<dyn Shape>>()
    );
    println!("    &dyn Shape          = {} 字节", size_of::<&dyn Shape>());
    println!(
        "    &[i32]              = {} 字节（指针 + 长度）",
        size_of::<&[i32]>()
    );
    println!("    Box<[i32]>          = {} 字节", size_of::<Box<[i32]>>());
    println!(
        "    Vec<i32>            = {} 字节（指针 + 长度 + 容量）",
        size_of::<Vec<i32>>()
    );
    println!(
        "    Box<dyn Fn(i32)->i32> = {} 字节",
        size_of::<Box<dyn Fn(i32) -> i32>>()
    );
    println!(
        "    Box<dyn Debug + Send> = {} 字节（Send 是标记，不增加指针）",
        size_of::<Box<dyn Debug + Send>>()
    );
    println!(
        "    Circle / Rect / Unit 本身 = {} / {} / {} 字节（所以 dyn 的大小在运行时才知道）",
        size_of::<Circle>(),
        size_of::<Rect>(),
        size_of::<Unit>()
    );
    println!(
        "    size_of_val(&*shapes[1]) = {}（通过 vtable 读出真实大小）",
        std::mem::size_of_val(&*shapes[1])
    );

    step(3, "Drop 通过 vtable 找到真实类型");
    println!("    现在 drop 整个 Vec，先后顺序就是元素顺序：");
    drop(shapes);

    step(4, "Box::leak：得到 &'static mut");
    let cfg = leak_config("app");
    cfg.push("debug=true".to_string());
    println!("    leak 出来的配置：{cfg:?}");
    // 把它降级成 &'static 共享引用，可以随便复制、跨线程传（Vec<String> 是 Sync）
    let shared: &'static Vec<String> = cfg;
    let copy1 = shared;
    let copy2 = shared;
    println!("    两份引用指向同一块内存：{}", std::ptr::eq(copy1, copy2));
    // 这块内存永远不会被释放（直到进程退出）。可以用 Box::from_raw 收回，但那是 unsafe。

    step(5, "Box<[T]> 与 Box<str>");
    let v = vec![1, 2, 3, 4, 5];
    println!(
        "    Vec: len = {}, capacity >= len: {}",
        v.len(),
        v.capacity() >= v.len()
    );
    let bs: Box<[i32]> = v.into_boxed_slice(); // 丢掉多余容量
    println!("    Box<[i32]> = {bs:?}，len = {}", bs.len());
    let back: Vec<i32> = bs.into_vec(); // 不复制：Box<[T]> 与 Vec 之间零成本转换（capacity = len）
    println!("    转回 Vec：{back:?}");

    let s = String::from("hello box str");
    let bstr: Box<str> = s.into_boxed_str();
    println!("    Box<str> = {bstr}，len = {}", bstr.len());
    let lit: Box<str> = "字面量也能直接变成 Box<str>".into();
    println!("    {lit}");
    let arr_in_box: Box<[i32]> = Box::new([10, 20, 30]); // Box<[i32; 3]> 经 unsized coercion 变成 Box<[i32]>
    println!("    Box<[i32; 3]> → Box<[i32]>：{arr_in_box:?}");

    step(6, "Box<dyn Fn>：把不同闭包放进同一个 Vec");
    let offset = 100;
    let pipeline: Vec<Box<dyn Fn(i32) -> i32>> = vec![
        Box::new(|x| x + 1),
        Box::new(|x| x * 2),
        Box::new(move |x| x + offset), // 捕获了 offset，所以每个闭包类型不同，只能装箱
    ];
    let out = pipeline.iter().fold(5, |acc, f| f(acc));
    println!("    ((5 + 1) * 2) + 100 = {out}");

    step(7, "Box<dyn Error> 与 ?");
    for input in ["21", "abc", "5000"] {
        match parse_and_double(input) {
            Ok(v) => println!("    {input:>5} → Ok({v})"),
            Err(e) => println!("    {input:>5} → Err({e})"),
        }
    }

    step(8, "Box<dyn Trait> 的向下转换提示");
    println!("    想从 Box<dyn Any> 取回具体类型用 downcast::<T>()，详见 c18_any_downcast");

    println!("\n全部完成");
}
