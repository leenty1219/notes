//! # i09_naming_conventions：命名约定一次看全
//!
//! 运行：`cargo run -p lab --bin i09_naming_conventions`
//!
//! 一个小集合类型 `Bag`，把标准库里常见的方法前缀/后缀全演示一遍：
//! `new / with_capacity / from_* / default`、`as_* / to_* / into_*`、
//! `is_* / has_*`、`get / get_mut / get_or / first / first_mut`、
//! `iter / iter_mut / into_iter`（含 `IntoIterator for &Bag / &mut Bag / Bag`）、
//! `with_*`（消耗式 builder）、`try_*`、`*_or / *_or_else / *_or_default`、`*_unchecked`。
//!
//! 观察输出：每一行前面的标签就是被演示的方法名，输出里能看到所有权变化（`into_*` 之后原变量失效）。
//!
//! ## 试着改改
//! 1. 在 `into_vec` 调用之后再用 `bag.len()`
//!    → 编译错误 E0382（borrow of moved value: `bag`）；这就是 `into_*` 的信号：消耗 self。
//! 2. 把 `for x in &bag` 改成 `for x in bag`，然后循环后再用 `bag`
//!    → 编译错误 E0382；`for x in &bag` 走的是 `IntoIterator for &Bag`。
//! 3. 删掉 `impl<'a> IntoIterator for &'a mut Bag` 后写 `for x in &mut bag { *x += 1 }`
//!    → 编译错误 E0277（`&mut Bag` is not an iterator）。
//! 4. 在 `unsafe` 块外调用 `bag.get_unchecked(0)`
//!    → 编译错误 E0133（call to unsafe function is unsafe and requires unsafe block）。

use std::fmt;

#[derive(Debug, Clone, Default, PartialEq)]
struct Bag {
    items: Vec<i32>,
    label: String,
}

impl Bag {
    // ---- 构造 ----
    /// `new`：最基础的构造器，通常不带参数或只带必需参数
    fn new() -> Self {
        Bag::default()
    }

    /// `with_capacity`：std 里 Vec / String / HashMap 都有；预分配
    fn with_capacity(n: usize) -> Self {
        Bag {
            items: Vec::with_capacity(n),
            label: String::new(),
        }
    }

    /// `from_*`：从某种具体来源构造（std 例：`String::from_utf8`、`Duration::from_secs`）
    fn from_slice(xs: &[i32]) -> Self {
        Bag {
            items: xs.to_vec(),
            label: String::new(),
        }
    }

    // ---- with_*：消耗式 builder 里"带上某项配置" ----
    fn with_label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    fn push(&mut self, x: i32) {
        self.items.push(x);
    }

    fn len(&self) -> usize {
        self.items.len()
    }

    // clippy::len_without_is_empty 要求有 len 就配一个 is_empty
    fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    // ---- as_*：廉价的借用视图（O(1)，&self → &Other）----
    fn as_slice(&self) -> &[i32] {
        &self.items
    }
    fn as_mut_slice(&mut self) -> &mut [i32] {
        &mut self.items
    }

    // ---- to_*：昂贵（要分配/拷贝/计算），保留原值 ----
    fn to_vec(&self) -> Vec<i32> {
        self.items.clone()
    }
    fn to_csv(&self) -> String {
        self.items
            .iter()
            .map(|n| n.to_string())
            .collect::<Vec<_>>()
            .join(",")
    }

    // ---- into_*：消耗 self（所有权转移）----
    fn into_vec(self) -> Vec<i32> {
        self.items // 不用克隆：直接把内部的 Vec move 出去
    }

    // ---- is_* / has_*：返回 bool 的谓词 ----
    fn has_label(&self) -> bool {
        !self.label.is_empty()
    }
    fn is_sorted_asc(&self) -> bool {
        self.items.is_sorted()
    }

    // ---- get / get_mut：返回 Option，而不是 get_xxx 前缀 ----
    fn get(&self, i: usize) -> Option<&i32> {
        self.items.get(i)
    }
    fn get_mut(&mut self, i: usize) -> Option<&mut i32> {
        self.items.get_mut(i)
    }

    // 约定：getter 不加 get_ 前缀，直接叫字段名
    fn label(&self) -> &str {
        &self.label
    }

    // ---- 后缀：_or / _or_else / _or_default ----
    fn get_or(&self, i: usize, default: i32) -> i32 {
        self.items.get(i).copied().unwrap_or(default) // default 立即求值
    }
    fn get_or_else(&self, i: usize, f: impl FnOnce() -> i32) -> i32 {
        self.items.get(i).copied().unwrap_or_else(f) // 只有缺失时才调用 f（惰性）
    }
    fn get_or_default(&self, i: usize) -> i32 {
        self.items.get(i).copied().unwrap_or_default()
    }

    // ---- try_*：可能失败，返回 Result / Option ----
    fn try_push_small(&mut self, x: i32) -> Result<(), i32> {
        if x.abs() < 1000 {
            self.items.push(x);
            Ok(())
        } else {
            Err(x) // 把值还给调用者
        }
    }

    // ---- *_unchecked：跳过检查，unsafe ----
    /// # Safety
    /// 调用者必须保证 `i < self.len()`。
    unsafe fn get_unchecked(&self, i: usize) -> &i32 {
        // SAFETY: 由调用者保证 i 在范围内
        unsafe { self.items.get_unchecked(i) }
    }

    // ---- iter / iter_mut：返回迭代器的"命名方法"----
    fn iter(&self) -> std::slice::Iter<'_, i32> {
        self.items.iter()
    }
    fn iter_mut(&mut self) -> std::slice::IterMut<'_, i32> {
        self.items.iter_mut()
    }
}

// ---- IntoIterator 三件套：for 循环语法糖靠它 ----
// for x in bag   → IntoIterator for Bag   (Item = i32)      消耗
// for x in &bag  → IntoIterator for &Bag  (Item = &i32)     只读借用
// for x in &mut bag → IntoIterator for &mut Bag (Item = &mut i32) 可变借用
impl IntoIterator for Bag {
    type Item = i32;
    type IntoIter = std::vec::IntoIter<i32>;
    fn into_iter(self) -> Self::IntoIter {
        self.items.into_iter()
    }
}
impl<'a> IntoIterator for &'a Bag {
    type Item = &'a i32;
    type IntoIter = std::slice::Iter<'a, i32>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}
impl<'a> IntoIterator for &'a mut Bag {
    type Item = &'a mut i32;
    type IntoIter = std::slice::IterMut<'a, i32>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter_mut()
    }
}

// Display → to_string 白送；Debug 用 derive
impl fmt::Display for Bag {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Bag<{}>({})", self.label, self.to_csv())
    }
}

// 类型名 UpperCamelCase；缩写按单词处理：Uuid 而不是 UUID，HttpClient 而不是 HTTPClient
#[derive(Debug)]
#[allow(dead_code)] // 只是展示命名
struct HttpUuidParser;
// 常量 SCREAMING_SNAKE_CASE；函数/变量/模块 snake_case
const MAX_ITEMS: usize = 3;

fn main() {
    println!("== 构造：new / with_capacity / from_* / with_* ==");
    let mut bag = Bag::with_capacity(4).with_label("demo");
    for x in [3, 1, 2] {
        bag.push(x);
    }
    println!(
        "{bag}  empty={} Bag::new().is_empty()={}",
        bag.is_empty(),
        Bag::new().is_empty()
    );
    println!("from_slice: {}", Bag::from_slice(&[9, 8]).with_label("fs"));

    println!("\n== as_ / to_ / into_ ==");
    println!("as_slice (借用，O(1)) = {:?}", bag.as_slice());
    bag.as_mut_slice().sort(); // as_mut_*：可变视图
    println!("as_mut_slice().sort() 后 = {:?}", bag.as_slice());
    println!(
        "to_vec (克隆)        = {:?}  bag 仍可用 len={}",
        bag.to_vec(),
        bag.len()
    );
    println!("to_csv (分配 String) = {:?}", bag.to_csv());

    println!("\n== is_ / has_ / getter ==");
    println!(
        "has_label={} is_sorted_asc={} label()={:?}",
        bag.has_label(),
        bag.is_sorted_asc(),
        bag.label()
    );

    println!("\n== get / get_mut / _or / _or_else / _or_default ==");
    println!("get(0)={:?} get(99)={:?}", bag.get(0), bag.get(99));
    if let Some(x) = bag.get_mut(0) {
        *x *= 10;
    }
    println!("get_mut(0) 乘 10 后 get(0)={:?}", bag.get(0));
    println!(
        "get_or(99, -1)={} get_or_else(99, || 7*6)={} get_or_default(99)={}",
        bag.get_or(99, -1),
        bag.get_or_else(99, || 7 * 6),
        bag.get_or_default(99)
    );

    println!("\n== try_ ==");
    println!("try_push_small(5)    = {:?}", bag.try_push_small(5));
    println!("try_push_small(5000) = {:?}", bag.try_push_small(5000));

    println!("\n== unchecked ==");
    // SAFETY: bag 此时有 4 个元素，下标 0 合法
    let first = unsafe { bag.get_unchecked(0) };
    println!("get_unchecked(0) = {first}");

    println!("\n== iter / iter_mut / into_iter ==");
    for x in &bag {
        print!("&bag:{x} ");
    }
    println!();
    for x in &mut bag {
        *x += 1;
    }
    println!(
        "for x in &mut bag {{ *x += 1 }} 后：{}",
        bag.iter()
            .map(|n| n.to_string())
            .collect::<Vec<_>>()
            .join(" ")
    );
    let doubled: Vec<i32> = bag.iter().map(|x| x * 2).collect();
    println!("iter().map(*2) = {doubled:?}");
    let v = bag.clone().into_iter().rev().collect::<Vec<_>>();
    println!("clone().into_iter().rev() = {v:?}");

    println!("\n== into_vec（消耗）==");
    let v = bag.into_vec();
    println!("into_vec → {v:?}  （bag 已被 move，不能再用）");

    println!("\n== 命名风格 ==");
    println!("{:?} MAX_ITEMS={MAX_ITEMS}", HttpUuidParser);
}
