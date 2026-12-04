//! # c10_generic_basics：泛型函数 / 结构体 / 枚举 / 方法 / 关联函数
//!
//! 运行：`cargo run -p lab --bin c10_generic_basics`
//!
//! 观察：每个 `[步骤N]` 对应下面代码里同名注释；泛型只写一份代码，编译器按用到的类型各生成一份（单态化）。
//!
//! ## 试着改改
//! 1. 把 `largest` 的约束 `T: PartialOrd` 删掉，会得到 E0369（二元运算 `>` 不能用在 `T` 上）。
//! 2. 给 `Point<T>` 的 `Point { x: 1, y: 2.5 }` 试试：E0308，因为 x、y 共用同一个 `T`。
//! 3. 把 `largest` 改成返回 `T`（去掉引用）而且不加 `Copy`：E0508 / E0507（不能从切片里移出元素）。
//! 4. 把 `Point<T>` 里的 `impl Point<f64>` 改成调用 `Point<i32>::distance_from_origin`：E0599（该类型没有此方法）。

use std::fmt::Debug;

/// 返回切片中最大元素的引用。返回引用 => 不需要 Copy/Clone。
fn largest<T: PartialOrd>(list: &[T]) -> &T {
    let mut max = &list[0];
    for item in list {
        if item > max {
            max = item;
        }
    }
    max
}

/// 同一个 T：x 和 y 必须同类型。
#[derive(Debug, Clone, PartialEq)]
struct Point<T> {
    x: T,
    y: T,
}

/// 两个不同类型参数：x 是 X，y 是 Y。
#[derive(Debug)]
struct Pair<X, Y> {
    x: X,
    y: Y,
}

impl<X, Y> Pair<X, Y> {
    /// 方法自己再引入新的泛型参数 X2/Y2：把两个 Pair 的字段交叉混合。
    fn mixup<X2, Y2>(self, other: Pair<X2, Y2>) -> Pair<X, Y2> {
        Pair {
            x: self.x,
            y: other.y,
        }
    }
}

// 对所有 T 都有的方法。
impl<T> Point<T> {
    /// 泛型“关联函数”（没有 self），类似构造器；调用写 `Point::new(..)`。
    fn new(x: T, y: T) -> Self {
        Point { x, y }
    }
    fn x(&self) -> &T {
        &self.x
    }
}

// 只给 Point<f64> 的方法：其他 Point<i32> 没有它。
impl Point<f64> {
    fn distance_from_origin(&self) -> f64 {
        (self.x.powi(2) + self.y.powi(2)).sqrt()
    }
}

/// 自己写一个“标准库同款”的枚举：Option / Result 就是泛型枚举。
#[derive(Debug)]
enum MyOption<T> {
    Nothing,
    Just(T),
}

#[derive(Debug)]
enum MyResult<T, E> {
    Good(T),
    Bad(E),
}

fn describe<T: Debug>(label: &str, v: T) {
    println!("  {label:<12} = {v:?}");
}

fn main() {
    println!("[步骤1] 泛型函数 largest：同一份源码处理 i32 / f64 / char / &str");
    describe("i32", largest(&[34, 50, 25, 100, 65]));
    describe("f64", largest(&[1.5, 0.2, 9.75]));
    describe("char", largest(&['y', 'm', 'a', 'q']));
    describe("&str", largest(&["pear", "apple", "zebra"]));

    println!("[步骤2] 泛型结构体 Point<T>");
    let int_pt = Point::new(5, 10);
    let float_pt = Point::new(1.0, 4.0);
    describe("int_pt", &int_pt);
    describe("float_pt", &float_pt);
    println!("  int_pt.x() = {}", int_pt.x());
    // 只有 Point<f64> 才有 distance_from_origin：
    println!(
        "  float_pt 到原点距离 = {:.3}",
        Point::new(3.0, 4.0).distance_from_origin()
    );
    let _ = float_pt;

    println!("[步骤3] 两个类型参数 + 方法内再引入泛型 (mixup)");
    let a = Pair { x: 5, y: 10.4 };
    let b = Pair { x: "Hello", y: 'c' };
    let c = a.mixup(b);
    describe("mixup 结果", &c);

    println!("[步骤4] 自己定义泛型枚举");
    let some: MyOption<i32> = MyOption::Just(3);
    let none: MyOption<i32> = MyOption::Nothing;
    describe("some", &some);
    describe("none", &none);
    let ok: MyResult<u8, String> = MyResult::Good(7);
    let err: MyResult<u8, String> = MyResult::Bad("boom".to_string());
    describe("ok", &ok);
    describe("err", &err);

    println!("[步骤5] 类型推断 vs 显式标注");
    let v = Vec::new(); // 此时 T 未知……
    let mut v = v;
    v.push(1u8); // ……这行才让编译器推出 Vec<u8>
    describe("v", &v);
    let parsed = "42".parse::<i64>().unwrap(); // turbofish 显式指定
    describe("parsed", parsed);
    println!("完成。");
}
