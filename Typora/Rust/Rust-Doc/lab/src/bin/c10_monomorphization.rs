//! # c10_monomorphization：单态化(静态分发) vs 动态分发(vtable)
//!
//! 运行：`cargo run -p lab --bin c10_monomorphization`（建议再试 `--release`）
//!
//! 观察：
//! * `&dyn Trait` 是“胖指针”（数据指针 + vtable 指针），是 `&T` 的两倍大小；
//! * 泛型函数对每个具体类型生成一份代码；dyn 版本只有一份，通过 vtable 间接调用。
//!
//! ## 试着改改
//! 1. 把 `Shape` 里加一个 `fn dup(&self) -> Self;`，再用 `&dyn Shape`：E0038（不能做成 trait 对象）。
//! 2. 把 `static_sum` 的泛型参数换成 `&dyn Shape` 的切片，对比运行时间（`--release`）。
//! 3. 用 `std::any::type_name::<T>()` 观察 `generic_name::<T>` 对每个 T 各是一份。
//! 4. 在 `Vec<Box<dyn Shape>>` 里塞一个泛型函数不方便处理的混合类型，体会静态分发做不到“异构集合”。

use std::any::type_name;
use std::time::Instant;

trait Shape {
    fn area(&self) -> f64;
}
struct Circle(f64);
struct Square(f64);
impl Shape for Circle {
    fn area(&self) -> f64 {
        std::f64::consts::PI * self.0 * self.0
    }
}
impl Shape for Square {
    fn area(&self) -> f64 {
        self.0 * self.0
    }
}

/// 静态分发：编译器会生成 static_sum::<Circle> 和 static_sum::<Square> 两个函数。
fn static_sum<T: Shape>(items: &[T]) -> f64 {
    items.iter().map(|s| s.area()).sum()
}

/// 动态分发：只有一份代码，每次 area() 通过 vtable 间接调用。
fn dyn_sum(items: &[Box<dyn Shape>]) -> f64 {
    items.iter().map(|s| s.area()).sum()
}

fn generic_name<T>(_: &T) -> &'static str {
    type_name::<T>()
}

fn main() {
    println!("[步骤1] 指针大小：瘦指针 vs 胖指针");
    println!("  &Circle             = {} 字节", size_of::<&Circle>());
    println!(
        "  &dyn Shape          = {} 字节 (数据指针 + vtable 指针)",
        size_of::<&dyn Shape>()
    );
    println!(
        "  Box<dyn Shape>      = {} 字节",
        size_of::<Box<dyn Shape>>()
    );
    println!(
        "  &[i32]（切片也是胖）= {} 字节 (指针 + 长度)",
        size_of::<&[i32]>()
    );
    println!("  &str                = {} 字节", size_of::<&str>());
    println!(
        "  Option<&dyn Shape>  = {} 字节 (空指针优化)",
        size_of::<Option<&dyn Shape>>()
    );

    println!("[步骤2] 单态化：每个具体 T 一份代码");
    println!("  generic_name(&1u8)  -> {}", generic_name(&1u8));
    println!("  generic_name(&\"s\")  -> {}", generic_name(&"s"));
    println!(
        "  函数地址 (u8 版 vs i64 版，不同)：{:p} vs {:p}",
        generic_name::<u8> as fn(&u8) -> &'static str,
        generic_name::<i64> as fn(&i64) -> &'static str
    );

    println!("[步骤3] 异构集合只有 dyn 能做");
    let zoo: Vec<Box<dyn Shape>> = vec![
        Box::new(Circle(1.0)),
        Box::new(Square(2.0)),
        Box::new(Circle(0.5)),
    ];
    println!("  dyn_sum = {:.4}", dyn_sum(&zoo));
    let circles = vec![Circle(1.0), Circle(0.5)];
    println!("  static_sum(圆) = {:.4}", static_sum(&circles));

    println!("[步骤4] 粗略计时（debug 模式下数字没意义，请加 --release）");
    let n = 2_000_000;
    let circles: Vec<Circle> = (0..n).map(|i| Circle(i as f64 * 1e-6)).collect();
    let boxed: Vec<Box<dyn Shape>> = (0..n)
        .map(|i| Box::new(Circle(i as f64 * 1e-6)) as Box<dyn Shape>)
        .collect();
    let t = Instant::now();
    let a = static_sum(&circles);
    let d1 = t.elapsed();
    let t = Instant::now();
    let b = dyn_sum(&boxed);
    let d2 = t.elapsed();
    println!("  静态 {d1:?} (结果 {a:.3})  动态 {d2:?} (结果 {b:.3})");
    println!(
        "  结论：动态分发多一次间接调用 + 阻止内联；每个对象还各占一次堆分配。大多数场景差别可忽略。"
    );
}
