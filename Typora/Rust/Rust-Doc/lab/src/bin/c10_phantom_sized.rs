//! # c10_phantom_sized：PhantomData、`?Sized`、默认类型参数、turbofish
//!
//! 运行：`cargo run -p lab --bin c10_phantom_sized`
//!
//! 观察：`Meters`/`Feet` 在运行期零开销，但编译期互不兼容；`?Sized` 让函数接受 `str`、`[T]`、`dyn Trait`。
//!
//! ## 试着改改
//! 1. 把 `Length<Meters>` 与 `Length<Feet>` 相加：E0308。
//! 2. 去掉 `?Sized`，用 `show_len("abc")` 里的 `str`：E0277（`str` 的大小在编译期未知）。
//! 3. 删掉 `Length` 里的 `PhantomData` 字段：E0392（参数 `U` 从未使用）。
//! 4. 把 `"5".parse()` 的 turbofish 删掉且不加标注：E0284（type annotations needed）。

use std::fmt::Debug;
use std::marker::PhantomData;
use std::ops::Add;

// ---------- PhantomData：用类型做“单位标签” ----------
#[derive(Debug)]
struct Meters;
#[derive(Debug)]
struct Feet;

/// `Unit` 不出现在任何字段里，所以必须用 PhantomData<Unit> “假装”拥有它，
/// 否则 E0392。PhantomData 本身大小为 0。
struct Length<Unit> {
    value: f64,
    _unit: PhantomData<Unit>,
}

impl<Unit> Length<Unit> {
    fn new(value: f64) -> Self {
        Length {
            value,
            _unit: PhantomData,
        }
    }
}

impl<Unit> Add for Length<Unit> {
    type Output = Length<Unit>;
    fn add(self, rhs: Self) -> Self::Output {
        Length::new(self.value + rhs.value)
    }
}

impl Length<Feet> {
    fn to_meters(&self) -> Length<Meters> {
        Length::new(self.value * 0.3048)
    }
}

// ---------- ?Sized ----------
/// 默认所有泛型参数都隐含 `T: Sized`。`?Sized` 是“放宽”：T 可以是 str / [i32] / dyn Trait。
/// 因为 T 的大小未知，所以只能通过引用 `&T` 使用它。
fn show_len<T: ?Sized + Debug>(v: &T) -> usize {
    println!("  值 = {v:?}, size_of_val = {}", size_of_val(v));
    size_of_val(v)
}

// ---------- 默认类型参数 ----------
/// 和标准库 `trait Add<Rhs = Self>` 一样：不写 Rhs 就默认等于 Self。
trait Combine<Rhs = Self> {
    type Out;
    fn combine(self, rhs: Rhs) -> Self::Out;
}
impl Combine for i32 {
    type Out = i32;
    fn combine(self, rhs: i32) -> i32 {
        self * 10 + rhs
    }
}
impl Combine<&str> for i32 {
    type Out = String;
    fn combine(self, rhs: &str) -> String {
        format!("{self}{rhs}")
    }
}

/// 结构体也能有默认类型参数：`Wrapper` 等价于 `Wrapper<i32>`。
#[derive(Debug, Default)]
struct Wrapper<T = i32>(T);

fn main() {
    println!("[步骤1] PhantomData 做类型标签");
    let a: Length<Meters> = Length::new(3.0);
    let b: Length<Meters> = Length::new(4.5);
    let sum = a + b;
    println!("  3m + 4.5m = {} m", sum.value);
    let ft: Length<Feet> = Length::new(10.0);
    println!("  10ft = {:.3} m", ft.to_meters().value);
    println!(
        "  size_of Length<Meters> = {}, size_of f64 = {}（PhantomData 零开销）",
        size_of::<Length<Meters>>(),
        size_of::<f64>()
    );
    println!(
        "  size_of PhantomData<String> = {}",
        size_of::<PhantomData<String>>()
    );

    println!("[步骤2] ?Sized：同一个函数接受 str / 切片 / 固定数组 / dyn Debug");
    show_len("héllo"); // T = str
    show_len(&[1u16, 2, 3][..]); // T = [u16]
    show_len(&[1u16, 2, 3]); // T = [u16; 3]
    let d: &dyn Debug = &42u64; // T = dyn Debug
    show_len(d);

    println!("[步骤3] 默认类型参数");
    println!("  1.combine(2)       = {}", 1.combine(2));
    println!(
        "  1.combine(\"abc\") = {}",
        Combine::<&str>::combine(1, "abc")
    );
    let w: Wrapper = Wrapper::default();
    let w2: Wrapper<&str> = Wrapper("x");
    println!("  Wrapper = {w:?}, Wrapper<&str> = {w2:?}");

    println!("[步骤4] turbofish ::<>");
    let n = "5".parse::<u8>().unwrap();
    let v = (1..=4).collect::<Vec<_>>(); // `_` 让编译器推断元素类型
    let s: u32 = (1..=4).sum(); // 另一种：用变量类型标注
    let t = (1..=4).sum::<u32>();
    println!("  parse::<u8> = {n}, collect::<Vec<_>> = {v:?}, sum = {s} / {t}");
    let e = Vec::<String>::with_capacity(4); // 给“类型”加 turbofish
    println!(
        "  Vec::<String>::with_capacity(4).capacity() >= 4: {}",
        e.capacity() >= 4
    );
    let z = std::mem::size_of::<(u8, u32)>(); // 函数上的 turbofish
    println!("  size_of::<(u8,u32)>() = {z}");
}
