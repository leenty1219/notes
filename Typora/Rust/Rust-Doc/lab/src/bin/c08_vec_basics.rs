//! # c08_vec_basics —— Vec<T> 入门:创建 / 更新 / 读取 / 遍历 / 枚举装多类型 / Drop
//!
//! 运行:`cargo run -p lab --bin c08_vec_basics`
//!
//! 对应官方:ch08-01 Storing Lists of Values with Vectors。
//! 对应文档:docs/ch08-collections.md 的「Vec<T>」一节。
//!
//! ## 观察什么
//! - 输出里的 `【步骤 N】` 标记和下面 `step_xxx` 函数一一对应。
//! - `v[100]` 与 `v.get(100)` 的区别:前者 panic(被 catch_unwind 接住并打印位置),后者返回 `None`。
//! - 最后一步:Vec 离开作用域时,元素按**声明顺序**依次 drop。
//!
//! ## 试着改改
//! 1. 在 `step_read` 里取消注释「借用冲突」那几行:`let first = &v[0]; v.push(6); println!("{first}");`
//!    编译器会报 **E0502**(不能在持有不可变引用时再可变借用)。想一想为什么:push 可能让 Vec 搬家。
//! 2. 把 `step_enum` 里 `Cell::Text(...)` 换成 `Cell::Bool(true)`(没有这个变体),看 **E0599**;
//!    再试着直接写 `vec![1, "two"]`,看 **E0308**(Vec 只能装同一种类型)。
//! 3. 把 `step_iterate` 里 `for n in &mut v { *n += 50; }` 的 `*` 删掉,看 **E0368**(`&mut i32` 不能直接 `+=`)。
//! 4. 在 `step_drop` 里把 `let _a = ...` 改成 `let _ = Noisy("a")`,观察 drop 时机变到"立刻"。
// 演示用:这里故意用 vec!/push 等写法来展示 API,所以关掉对应的 clippy 提示
#![allow(clippy::useless_vec, clippy::vec_init_then_push)]

use std::panic::{self, AssertUnwindSafe};

/// 捕获 panic 并把 payload 里的消息取出来。
/// 平时业务代码不该这样写,这里只是为了让一个程序能连续演示多个"会 panic 的写法"。
fn catch<R>(f: impl FnOnce() -> R) -> Result<R, String> {
    panic::catch_unwind(AssertUnwindSafe(f)).map_err(|payload| {
        if let Some(s) = payload.downcast_ref::<String>() {
            s.clone()
        } else if let Some(s) = payload.downcast_ref::<&str>() {
            (*s).to_string()
        } else {
            "<未知 payload>".to_string()
        }
    })
}

fn main() {
    // 自定义 panic 钩子:默认钩子会往 stderr 打一大段,这里改成一行,方便对照
    panic::set_hook(Box::new(|info| {
        if let Some(loc) = info.location() {
            println!("   (panic 钩子)发生在 {}:{}", loc.file(), loc.line());
        }
    }));

    step_create();
    step_update();
    step_read();
    step_iterate();
    step_enum();
    step_drop();
}

fn step_create() {
    println!("【步骤 1】创建 Vec");
    // 方式一:Vec::new(),必须能推断出元素类型(这里靠后面的 push 推断)
    let mut a = Vec::new();
    a.push(1_i32);
    println!("  Vec::new + push      : {a:?}");

    // 方式二:vec! 宏,最常用
    let b = vec![1, 2, 3];
    println!("  vec![1, 2, 3]        : {b:?}");

    // 方式三:vec![值; 个数] —— 值必须 Clone
    let c = vec![0_u8; 5];
    println!("  vec![0; 5]           : {c:?}");

    // 方式四:从迭代器 collect;类型标注告诉 collect 要造什么
    let d: Vec<u32> = (1..=5).map(|n| n * n).collect();
    println!("  (1..=5).map().collect: {d:?}");

    // 方式五:从数组 / 切片转换
    let e = Vec::from([10, 20, 30]);
    let f = [7, 8, 9].to_vec();
    println!("  Vec::from / to_vec   : {e:?} {f:?}");
}

fn step_update() {
    println!("【步骤 2】更新 Vec(必须 mut)");
    let mut v = Vec::new();
    for n in 5..=8 {
        v.push(n);
    }
    println!("  push 之后: {v:?}");
    let last = v.pop(); // 返回 Option<T>:空 Vec 返回 None
    println!("  pop()    : {last:?},剩下 {v:?}");
    let mut empty: Vec<i32> = Vec::new();
    println!("  空 Vec pop: {:?}", empty.pop());
}

fn step_read() {
    println!("【步骤 3】读取:索引 vs get");
    let v = vec![1, 2, 3, 4, 5];

    let third: &i32 = &v[2]; // 索引语法:越界会 panic
    println!("  &v[2]        = {third}");

    match v.get(2) {
        // get 返回 Option<&T>:越界是 None,不会 panic
        Some(x) => println!("  v.get(2)     = Some({x})"),
        None => println!("  v.get(2)     = None"),
    }

    println!("  v.get(100)   = {:?}", v.get(100));

    let r = catch(|| v[100]);
    println!("  v[100]       => {r:?}");

    // 借用规则演示(取消注释会 E0502):
    // let mut v2 = vec![1, 2, 3, 4, 5];
    // let first = &v2[0];
    // v2.push(6);
    // println!("{first}");
    //
    // 原因:push 可能触发扩容,把所有元素搬到新内存;`first` 就变成悬垂引用。
    // 借用检查器在编译期就把这种可能性拒绝了。
    let mut v2 = vec![1, 2, 3, 4, 5];
    let first = v2[0]; // 拷贝出 i32(Copy),不再借用 v2
    v2.push(6);
    println!("  先拷贝再 push: first={first}, v2={v2:?}");
}

fn step_iterate() {
    println!("【步骤 4】遍历");
    let mut v = vec![100, 32, 57];
    for n in &v {
        // n: &i32
        print!("  {n}");
    }
    println!();

    for n in &mut v {
        // n: &mut i32,要用 * 解引用才能改值
        *n += 50;
    }
    println!("  每个元素 +50 后: {v:?}");

    // enumerate 同时拿下标
    for (i, n) in v.iter().enumerate() {
        println!("  v[{i}] = {n}");
    }

    // for n in v  (按值):v 被 move 走,之后不能再用
    let mut sum = 0;
    for n in v {
        sum += n;
    }
    println!("  按值遍历求和: {sum}(此后 v 已被消耗)");
}

#[derive(Debug)]
enum Cell {
    Int(i32),
    Float(f64),
    Text(String),
}

fn step_enum() {
    println!("【步骤 5】用枚举在一个 Vec 里装多种类型");
    // Vec 只能装同一种类型,但"枚举的各个变体"属于同一个类型
    let row = vec![
        Cell::Int(3),
        Cell::Text(String::from("blue")),
        Cell::Float(10.12),
    ];
    for cell in &row {
        // match 强制你处理所有变体 —— 这是枚举比 "Vec<任意类型>" 更安全的地方
        let desc = match cell {
            Cell::Int(i) => format!("整数 {i}"),
            Cell::Float(f) => format!("浮点 {f}"),
            Cell::Text(s) => format!("文本 {s:?}"),
        };
        println!("  {desc}");
    }
    println!("  Debug: {row:?}");
}

/// 一个会在 drop 时吭声的类型,用来观察析构顺序
struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("    drop({})", self.0);
    }
}

fn step_drop() {
    println!("【步骤 6】Vec 被 drop 时,元素也被 drop");
    {
        let _v = vec![Noisy("a"), Noisy("b"), Noisy("c")];
        println!("  Vec 创建完毕,即将离开作用域…");
    } // <- 这里 Vec drop,元素按顺序 a, b, c 依次 drop
    println!("  作用域已结束");

    // 对比:单独的局部变量按"声明的反序"drop
    let _x = Noisy("x");
    let _y = Noisy("y");
    println!("  函数即将结束:y 会先于 x 被 drop(局部变量反序),Vec 内部则是正序");
}
