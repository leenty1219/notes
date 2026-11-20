//! # c15_box_basics：`Box<T>` 基础，把数据放到堆上
//!
//! 运行：`cargo run -p lab --bin c15_box_basics`
//!
//! ## 观察什么
//! - `Box::new(5)`：栈上只剩一个指针，5 在堆上；用 `*b` 取值，离开作用域自动释放。
//! - 打印 `Box` 里值的地址和栈变量的地址，直观看到「栈上的指针 → 堆上的数据」。
//! - `Box` 是唯一能用 `*b` 把值「搬出来」的智能指针（解引用移动）。
//! - 大数组移动时，`Box` 只复制 8 字节指针，而不是复制整个数组。
//! - `Box<T>` 与 `T` 在 `size_of` 上的区别；`Option<Box<T>>` 没有额外开销（空指针优化）。
//!
//! ## 试着改改
//! 1. 把步骤 3 里 `let s = *boxed;` 之后再使用 `boxed` → 编译错误 E0382（值已被搬出）。
//! 2. 把步骤 1 的 `let b = Box::new(5);` 改成 `let b = Box::new(5); *b = 6;` → E0594（b 没有 mut）；加上 `mut` 就能改。
//! 3. 在 main 里另加一行 `let huge = Box::new([0u8; 100_000_000]);`：debug 下它会先在栈上造出整个数组，
//!    运行时报 `thread 'main' has overflowed its stack`；改用 `vec![0u8; N].into_boxed_slice()` 就直接在堆上分配，不会溢出。
//! 4. 在步骤 5 里对比 `Option<Box<i32>>` 与 `Option<i32>` 的 size_of：前者没有额外开销，后者比 `i32` 多了标签。

use std::mem::size_of;

fn step(n: u32, title: &str) {
    println!("\n── [{n}] {title} ──");
}

/// 一个会在销毁时说话的类型，用来看 Box 什么时候释放。
struct Noisy(&'static str);
impl Drop for Noisy {
    fn drop(&mut self) {
        println!("    （drop）{} 被释放", self.0);
    }
}

fn takes_box(b: Box<[u8; 100_000]>) -> usize {
    // 参数传进来的只是一个指针；数组本身没有被复制
    b.len()
}

fn main() {
    step(1, "最小例子：Box::new(5)");
    {
        let b = Box::new(5);
        println!("    b = {b}，*b + 1 = {}", *b + 1);
        // Box 实现了 Display（委托给里面的值），所以可以直接 {b}
        let stack_addr = &b as *const Box<i32>;
        let heap_addr = &*b as *const i32;
        println!("    栈上的 b 在 {stack_addr:p}，它指向的堆数据在 {heap_addr:p}");
        println!("    （两个地址不一样：一个在栈，一个在堆；具体数值每次运行可能不同）");
    } // 这里 b 离开作用域：先释放堆内存，再弹出栈上的指针
    println!("    作用域结束，堆内存已释放");

    step(2, "Box 拥有数据：离开作用域时调用里面值的 Drop");
    {
        let _x = Box::new(Noisy("装在 Box 里的值"));
        println!("    即将离开作用域");
    }

    step(3, "解引用移动：*b 把值从 Box 里「搬」出来（Box 独有）");
    let boxed = Box::new(String::from("hello"));
    let s: String = *boxed; // 搬走之后 boxed 整体失效；堆内存随之释放
    println!("    搬出来的 s = {s}");
    // println!("{boxed}"); // ← 取消注释 → E0382: borrow of moved value
    // 对比：Rc / Arc / Vec 的 Deref 只给 &T，不允许 *rc 搬出（会报 E0507）。

    step(4, "大数据：移动 Box 只复制指针");
    let big = Box::new([0u8; 100_000]); // 先在栈上构造再搬到堆上（debug 下可能有一次大复制，release 通常被优化掉）
    println!(
        "    size_of::<Box<[u8; 100_000]>>() = {} 字节（就是一个指针）",
        size_of::<Box<[u8; 100_000]>>()
    );
    println!(
        "    size_of::<[u8; 100_000]>()      = {} 字节",
        size_of::<[u8; 100_000]>()
    );
    let n = takes_box(big); // big 的所有权移动到函数里，只搬了 8 字节
    println!("    函数里数到数组长度 = {n}");

    step(5, "Box 的大小与空指针优化");
    println!(
        "    size_of::<Box<i32>>()          = {}",
        size_of::<Box<i32>>()
    );
    println!(
        "    size_of::<Option<Box<i32>>>()  = {}（None 用空指针表示，没有额外开销）",
        size_of::<Option<Box<i32>>>()
    );
    println!(
        "    size_of::<Option<i32>>()       = {}（i32 本身 {} 字节，i32 没有「无效值」可借，Option 要多存标签）",
        size_of::<Option<i32>>(),
        size_of::<i32>()
    );
    println!(
        "    size_of::<&str>()              = {}（胖指针：地址 + 长度）",
        size_of::<&str>()
    );
    println!(
        "    size_of::<Box<str>>()          = {}（同样是胖指针）",
        size_of::<Box<str>>()
    );

    step(6, "Box<T> 可变：和普通变量一样看 mut");
    let mut counter = Box::new(10);
    *counter += 1;
    *counter *= 2;
    println!("    counter = {counter}");

    step(7, "Box 里的值可以直接调用方法（自动解引用）");
    let text = Box::new(String::from("rust"));
    println!(
        "    text.len() = {}，text.to_uppercase() = {}",
        text.len(),
        text.to_uppercase()
    );

    println!("\n全部完成");
}
