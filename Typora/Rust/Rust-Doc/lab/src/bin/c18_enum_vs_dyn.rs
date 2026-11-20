//! # c18_enum_vs_dyn：封闭集合用 enum，开放集合用 `dyn Trait`
//!
//! 运行：`cargo run -p lab --bin c18_enum_vs_dyn`
//!
//! 观察：
//! - 同一个"形状求面积"问题的三种解法：enum、`Box<dyn Trait>`、泛型。
//! - enum 的大小 = 最大变体 + 判别式；`Box<dyn>` 每个元素都是堆分配 + 虚表调用。
//! - 新增"操作"（如 perimeter）：enum 只改一处 match；新增"类型"：dyn 只加一个 impl。这就是表达式问题（Expression Problem）。
//!
//! 试着改改：
//! 1. 给 `ShapeEnum` 加一个 `Triangle` 变体但不改 `area`：E0004。
//! 2. 在 `ShapeDyn` 的 trait 里加 `fn perimeter(&self)->f64;`：每个 impl 都会报 E0046。
//! 3. 想让第三方 crate 也能加新形状？只有 dyn（或泛型）能做到，enum 做不到。

use std::mem::size_of;

// ---- A. enum：封闭集合 ----
enum ShapeEnum {
    Circle { r: f64 },
    Rect { w: f64, h: f64 },
}
impl ShapeEnum {
    fn area(&self) -> f64 {
        match self {
            ShapeEnum::Circle { r } => std::f64::consts::PI * r * r,
            ShapeEnum::Rect { w, h } => w * h,
        }
    }
}

// ---- B. dyn：开放集合 ----
trait ShapeDyn {
    fn area(&self) -> f64;
}
struct CircleD(f64);
struct RectD(f64, f64);
impl ShapeDyn for CircleD {
    fn area(&self) -> f64 {
        std::f64::consts::PI * self.0 * self.0
    }
}
impl ShapeDyn for RectD {
    fn area(&self) -> f64 {
        self.0 * self.1
    }
}

// ---- C. 泛型：同质集合，零开销 ----
fn total_area<T: ShapeDyn>(items: &[T]) -> f64 {
    items.iter().map(|s| s.area()).sum()
}

fn main() {
    println!("== A. enum ==");
    let v = [
        ShapeEnum::Circle { r: 1.0 },
        ShapeEnum::Rect { w: 2.0, h: 3.0 },
    ];
    println!("  总面积 {:.3}", v.iter().map(ShapeEnum::area).sum::<f64>());

    println!("== B. dyn ==");
    let v: Vec<Box<dyn ShapeDyn>> = vec![Box::new(CircleD(1.0)), Box::new(RectD(2.0, 3.0))];
    println!("  总面积 {:.3}", v.iter().map(|s| s.area()).sum::<f64>());

    println!("== C. 泛型（同类型切片）==");
    println!(
        "  总面积 {:.3}",
        total_area(&[RectD(1.0, 1.0), RectD(2.0, 2.0)])
    );

    println!("== 大小对比 ==");
    println!(
        "  ShapeEnum   = {} 字节（内联存储，无堆分配）",
        size_of::<ShapeEnum>()
    );
    println!(
        "  Box<dyn _>  = {} 字节（只是胖指针，数据在堆上）",
        size_of::<Box<dyn ShapeDyn>>()
    );
}
