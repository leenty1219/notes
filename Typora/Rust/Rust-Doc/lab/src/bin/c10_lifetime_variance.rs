//! # c10_lifetime_variance：子类型与型变（covariant / contravariant / invariant）
//!
//! 运行：`cargo run -p lab --bin c10_lifetime_variance`
//!
//! 观察：`&'long T` 可以当 `&'short T` 用（协变）；但 `&mut &'long T` 不能当 `&mut &'short T` 用（不变）。
//! 因为后者允许“把短命引用塞进长命的槽”，会造成悬垂引用。
//!
//! 速记：
//! | 类型                    | 对 `'a` 的型变 | 对 `T` 的型变 |
//! |-------------------------|----------------|---------------|
//! | `&'a T`                 | 协变           | 协变          |
//! | `&'a mut T`             | 协变           | **不变**      |
//! | `Box<T>` `Vec<T>` `Option<T>` | -        | 协变          |
//! | `Cell<T>` `RefCell<T>` `*mut T` | -      | **不变**      |
//! | `fn(T) -> U`            | -              | T 逆变，U 协变 |
//! | `PhantomData<T>`        | -              | 与 `T` 同     |
//!
//! ## 试着改改
//! 1. 取消注释 `[步骤3]` 里的 `println!("{slot}")`：E0597（`local` does not live long enough）。`&mut &str` 不变，`slot` 的类型被钉死成 `&'local str`。
//! 2. 取消注释 `shrink_inv`：`lifetime may not live long enough`（`Cell<&'a str>` 对 `'a` 不变）。
//! 3. 把 `Cov` 里的 `&'a str` 换成 `Cell<&'a str>`，再编译 `shrink_cov`：同样报错，亲手验证“里面放 Cell 就从协变变成不变”。

use std::cell::Cell;
use std::marker::PhantomData;

// ---------- 协变：长命可以当短命用 ----------
fn shorter<'short>(_a: &'short str, _b: &'short str) {}

fn covariant_demo() {
    let long: &'static str = "static";
    let owned = String::from("owned");
    // 'static 引用传给要求 'short 的参数：OK，'static 是任何 'a 的子类型
    shorter(long, &owned);
    println!("  &'static str 可以当作任意更短寿命的 &str 使用");
}

// ---------- 不变：&mut T 里的 T 不能缩短 ----------
/// 如果 &mut &'long str 能被当成 &mut &'short str，这个函数就能把短命引用塞进长命槽里。
fn overwrite<'a>(slot: &mut &'a str, val: &'a str) {
    *slot = val;
}

// ---------- 不变：Cell<&'a T> ----------
struct Inv<'a>(Cell<&'a str>);
struct Cov<'a>(&'a str);

fn shrink_cov<'long: 'short, 'short>(c: Cov<'long>) -> Cov<'short> {
    c // 协变：可以直接缩短
}
// fn shrink_inv<'long: 'short, 'short>(c: Inv<'long>) -> Inv<'short> { c } // 不变：E0308 / lifetime may not live long enough

// ---------- 逆变：函数参数 ----------
/// 能接受“任意 &str”的函数，当然也能接受“'static str”：
/// 所以 `for<'a> fn(&'a str)` 是 `fn(&'static str)` 的子类型。
fn takes_any(s: &str) -> usize {
    s.len()
}
fn fn_ptr_demo() {
    let general: for<'a> fn(&'a str) -> usize = takes_any;
    let specific: fn(&'static str) -> usize = general; // OK：泛化 -> 特化
    println!("  specific(\"abc\") = {}", specific("abc"));
}

// ---------- PhantomData 决定型变 ----------
struct CovMarker<'a>(PhantomData<&'a ()>); // 协变
struct InvMarker<'a>(PhantomData<fn(&'a ()) -> &'a ()>); // 不变（技巧：fn 参数和返回值同时出现）
fn use_cov<'s>(_: CovMarker<'s>, _: CovMarker<'s>) {}
fn use_inv<'s>(_: InvMarker<'s>, _: InvMarker<'s>) {}

fn main() {
    println!("[步骤1] 协变：&'static str -> &'short str");
    covariant_demo();

    println!("[步骤2] 结构体协变：Cov<'long> -> Cov<'short>");
    let s = String::from("hello");
    {
        let c: Cov<'_> = Cov("static text");
        let c2 = shrink_cov::<'static, '_>(c);
        println!("  收缩后 = {} / 局部 s = {s}", c2.0);
    }

    println!("[步骤3] 不变：&mut &str");
    let mut slot: &str = "初始 (static)";
    {
        let local = String::from("局部短命");
        // 这里 'a 被统一为 local 的生命周期，slot 的类型也相应被推断成“活得和 local 一样短”，
        // 所以 slot 在内层作用域之后就不能再用了：不变性让编译器无法偷偷把它“放宽”。
        overwrite(&mut slot, &local);
        println!("  内层：slot = {slot}");
    }
    // println!("{slot}"); // 取消注释：E0597（local 活得不够久）
    let slot2: &str = "另一个";
    let mut slot3: &str = "旧";
    overwrite(&mut slot3, slot2);
    println!("  slot3 = {slot3}（两者都是 'static 时没问题）");
    // fn evil：见文档里的“为什么 &mut T 对 T 不变”

    println!("[步骤4] Cell<&str> 同样不变");
    let inv = Inv(Cell::new("abc"));
    inv.0.set("def");
    println!("  inv = {}", inv.0.get());

    println!("[步骤5] 逆变：函数指针参数");
    fn_ptr_demo();

    println!("[步骤6] PhantomData<fn(&'a ())->&'a ()> 把标记变成不变");
    let a = String::from("a");
    let b = String::from("b");
    let _ = (&a, &b);
    use_cov(CovMarker(PhantomData), CovMarker(PhantomData));
    use_inv(InvMarker(PhantomData), InvMarker(PhantomData));
    println!("  OK");
}
