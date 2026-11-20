//! # c04_copy_vs_clone：Copy / Clone / Move 一张表看懂
//!
//! 运行：`cargo run -p lab --bin c04_copy_vs_clone`
//!
//! ## 观察什么
//! - 自定义类型默认是「移动」语义；加上 `#[derive(Clone, Copy)]` 之后赋值变成按位拷贝。
//! - 带堆数据的类型（String/Vec/Box）不能是 Copy；Copy 要求「所有字段都是 Copy」。
//! - `Rc::clone` 只是计数 +1，不复制数据——和 Swift/ObjC 的 retain 很像。
//!
//! ## 试着改改
//! 1. 给 `NotCopy` 加上 `Copy`（`#[derive(Clone, Copy)]`）→ 编译错误 E0204（字段 String 不是 Copy）。
//! 2. 去掉 `Point` 上的 `Copy`，再在 `let q = p;` 之后使用 p → E0382。
//! 3. 给 `Point` 手写 `impl Drop`，同时保留 `Copy` → E0184（Copy 与 Drop 不能共存）。
//! 4. 去掉 `Point` 的 `Clone` 只留 `Copy` → E0277（Copy 要求 Clone 是它的超 trait）。

use std::rc::Rc;

fn step(n: u32, title: &str) {
    println!("\n── 步骤 {n}：{title} ──");
}

/// 全是 Copy 字段 → 可以 derive Copy。注意：Copy 必须同时有 Clone。
#[derive(Debug, Clone, Copy, PartialEq)]
struct Point {
    x: f64,
    y: f64,
}

/// 含 String → 只能 Clone，不能 Copy。
#[derive(Debug, Clone)]
struct NotCopy {
    name: String,
    id: u32,
}

/// 自己实现 Clone：每次 clone 时打印，让「clone 发生了」可见。
#[derive(Debug)]
struct Noisy(u32);

impl Clone for Noisy {
    fn clone(&self) -> Self {
        println!("  >> Noisy({}) 被 clone 了", self.0);
        Noisy(self.0)
    }
}

fn show_size<T>(label: &str) {
    println!("  {label}: size_of = {} 字节", std::mem::size_of::<T>());
}

fn main() {
    println!("=== Copy / Clone / Move ===");

    step(1, "Copy 类型：赋值后两个都能用");
    let p = Point { x: 1.0, y: 2.0 };
    let q = p; // 按位拷贝
    println!("  p = {p:?}, q = {q:?}, 相等吗？{}", p == q);

    step(2, "非 Copy 类型：赋值就是 move");
    let a = NotCopy {
        name: "小明".to_string(),
        id: 1,
    };
    let b = a; // move
    // println!("{a:?}"); // E0382
    println!("  b = {b:?}");

    step(3, "非 Copy 类型要两份？显式 clone");
    let c = b.clone();
    println!("  b = {b:?}");
    println!(
        "  c = {c:?}（name 的堆内存是独立的：{:p} vs {:p}）",
        b.name.as_ptr(),
        c.name.as_ptr()
    );
    println!("  id 字段 {} / {}（id 是 u32，跟着一起拷贝）", b.id, c.id);

    step(4, "clone 什么时候发生？只在你写 .clone() 的时候");
    let n = Noisy(7);
    let _n2 = n.clone(); // 会打印
    let n3 = n; // move：不会打印
    println!("  move 之后没有任何 clone 输出，n3 = {n3:?}");

    step(5, "Rc：clone 只是引用计数 +1（类似 ObjC/Swift 的 retain）");
    let shared = Rc::new(String::from("共享的大数据"));
    println!("  创建后 strong_count = {}", Rc::strong_count(&shared));
    let shared2 = Rc::clone(&shared); // 习惯写 Rc::clone(&x)，一眼能看出「只是计数」
    println!(
        "  clone 后 strong_count = {}，指向同一块堆：{}",
        Rc::strong_count(&shared),
        Rc::ptr_eq(&shared, &shared2)
    );
    drop(shared2); // 相当于 release
    println!(
        "  drop 一个之后 strong_count = {}",
        Rc::strong_count(&shared)
    );

    step(6, "哪些标准库类型是 Copy？");
    fn is_copy<T: Copy>() {}
    is_copy::<i32>();
    is_copy::<f64>();
    is_copy::<bool>();
    is_copy::<char>();
    is_copy::<(i32, char)>();
    is_copy::<[u8; 4]>();
    is_copy::<&str>(); // 共享引用 &T 总是 Copy
    is_copy::<Option<i32>>(); // 内部是 Copy，Option 也是 Copy
    is_copy::<fn(i32) -> i32>();
    println!("  以上类型全部通过 T: Copy 检查（编译通过即证明）");
    println!("  不是 Copy：String / Vec<T> / Box<T> / &mut T / Rc<T>（编译器会拒绝）");

    step(7, "大小对比：Copy 不等于便宜，大数组拷贝也要 memcpy");
    show_size::<i32>("i32");
    show_size::<Point>("Point(2×f64)");
    show_size::<[u8; 1024]>("[u8; 1024]（Copy）");
    show_size::<String>("String（栈上的三个字）");
    show_size::<Vec<u8>>("Vec<u8>（栈上三个字）");
    show_size::<Box<[u8; 1024]>>("Box<[u8;1024]>（一个指针）");

    println!(
        "\n=== 速记：能 Copy 就是「按位复制 + 旧的还能用」；否则 move；想要两份就显式 clone ==="
    );
}
