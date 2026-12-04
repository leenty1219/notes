//! # c18_any_downcast：`Any` 与向下转型；enum 还是 trait 对象？
//!
//! 运行：`cargo run -p lab --bin c18_any_downcast`
//!
//! 观察：
//! - `dyn Any` 允许在运行时问"你到底是什么类型"：`is::<T>()` / `downcast_ref::<T>()`。
//! - `Box<dyn Any>` 用 `downcast::<T>()`，失败时把原 Box 还给你（Err）。
//! - trait 对象默认不能 downcast，要在 trait 里加 `fn as_any(&self) -> &dyn Any` 的小手续。
//! - `TypeId`、`type_name` 的区别：前者可比较，后者只给人看，不保证稳定。
//!
//! 试着改改：
//! 1. 把一个带借用的值装进 `Box<dyn Any>`（如 `fn f<'a>(s: &'a str) -> Box<dyn Any> { Box::new(s) }`）：error: lifetime may not live long enough——`Any` 要求 `'static`。
//! 2. 把 `Shape` 里的 `as_any` 删掉再 downcast：E0599。
//! 3. 用 `downcast_ref::<i64>()` 去试一个 i32 的值，观察得到 None。

use std::any::{Any, TypeId, type_name};

trait Shape: Any {
    fn area(&self) -> f64;
    // 手续：让 &dyn Shape 能变成 &dyn Any
    fn as_any(&self) -> &dyn Any;
}
struct Circle(f64);
struct Square(f64);
impl Shape for Circle {
    fn area(&self) -> f64 {
        std::f64::consts::PI * self.0 * self.0
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}
impl Shape for Square {
    fn area(&self) -> f64 {
        self.0 * self.0
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

fn describe(v: &dyn Any) -> String {
    if let Some(i) = v.downcast_ref::<i32>() {
        format!("i32: {i}")
    } else if let Some(s) = v.downcast_ref::<String>() {
        format!("String: {s}")
    } else if v.is::<&str>() {
        "是个 &str".to_string()
    } else {
        "不认识".to_string()
    }
}

fn name_of<T>(_: &T) -> &'static str {
    type_name::<T>()
}

fn main() {
    println!("== 1. &dyn Any ==");
    println!("  {}", describe(&42_i32));
    println!("  {}", describe(&String::from("hi")));
    println!("  {}", describe(&"literal"));
    println!("  {}", describe(&2.5_f32));

    println!("== 2. Box<dyn Any>::downcast ==");
    let b: Box<dyn Any> = Box::new(String::from("owned"));
    match b.downcast::<i32>() {
        Ok(i) => println!("  拿到 i32 {i}"),
        Err(back) => {
            // 失败时原样还回来
            println!(
                "  不是 i32，原对象还在，再试 String: {:?}",
                back.downcast::<String>().ok()
            );
        }
    }

    println!("== 3. 给 trait 对象加 downcast ==");
    let shapes: Vec<Box<dyn Shape>> = vec![Box::new(Circle(1.0)), Box::new(Square(2.0))];
    for s in &shapes {
        let kind = if let Some(c) = s.as_any().downcast_ref::<Circle>() {
            format!("圆 r={}", c.0)
        } else if s.as_any().is::<Square>() {
            "方".to_string()
        } else {
            "?".into()
        };
        println!("  {kind}, 面积 {:.2}", s.area());
    }

    println!("== 4. TypeId 与 type_name ==");
    println!(
        "  TypeId 相等? i32 vs i32: {}",
        TypeId::of::<i32>() == TypeId::of::<i32>()
    );
    println!(
        "  TypeId 相等? i32 vs u32: {}",
        TypeId::of::<i32>() == TypeId::of::<u32>()
    );
    println!("  type_name(&vec![1u8]) = {}", name_of(&vec![1u8]));
}
