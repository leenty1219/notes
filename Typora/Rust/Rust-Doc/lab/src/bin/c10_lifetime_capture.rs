//! # c10_lifetime_capture：`impl Trait` 的生命周期捕获规则（2024 版）与 `use<..>`
//!
//! 运行：`cargo run -p lab --bin c10_lifetime_capture`
//!
//! 观察：
//! * **edition 2024**：返回位置的 `impl Trait`（RPIT）自动捕获作用域内**所有**泛型参数和生命周期。
//! * **edition 2021 及以前**：只自动捕获类型参数，生命周期要手写 `+ '_` / `+ 'a`。
//! * 想“不捕获”某个生命周期时用 `use<..>` 精确列出要捕获的参数。
//!
//! ## 试着改改
//! 1. 把 `no_capture` 的 `+ use<>` 删掉：2024 版默认捕获 `'_`，`[步骤2]` 里 `tmp` 释放后继续用 `it` 就是 E0597（编译器还会提示 Rust 2024 捕获规则变了）。
//! 2. 把 `captured` 的返回类型改成 `impl Iterator<Item = char> + use<>`：E0700（hidden type captures lifetime that does not appear in bounds）。
//! 3. 把 `[步骤4]` 的 `use<'a>` 改成 `use<'a, 'b>`：结果被绑定到 `inner`，`it` 在 `inner` 释放后使用 => E0597。
//!

/// 2024 版：自动捕获 `'a`。返回的迭代器借用 s。
#[allow(clippy::needless_lifetimes)] // 演示：显式写出 'a
fn captured<'a>(s: &'a str) -> impl Iterator<Item = char> {
    s.chars().filter(|c| c.is_alphabetic())
}

/// 返回值不借用 s，只返回新数据：用 `use<>` 声明“什么都不捕获”。
/// 2024 版默认会捕获 `'a`，使得返回值被无谓地绑定到 s 的借用上。
fn no_capture(s: &str) -> impl Iterator<Item = usize> + use<> {
    let n = s.len();
    0..n
}

/// 捕获类型参数但不捕获生命周期：`use<T>`。
#[allow(clippy::needless_lifetimes)] // 演示
fn only_type<'a, T: Clone>(_label: &'a str, v: T) -> impl Fn() -> T + use<T> {
    move || v.clone()
}

/// 多个引用参数：想让结果只绑定其中一个？用 use<'a>。
#[allow(clippy::needless_lifetimes)] // 演示
fn first_only<'a, 'b>(a: &'a str, b: &'b str) -> impl Iterator<Item = char> + use<'a> {
    println!("  （b 仅被读取一次：{b}）");
    a.chars()
}

/// trait 方法里的 RPITIT 同样遵循捕获规则。
trait Source {
    fn lines(&self) -> impl Iterator<Item = &str>;
}
struct Text(String);
impl Source for Text {
    fn lines(&self) -> impl Iterator<Item = &str> {
        self.0.lines()
    }
}

fn main() {
    println!("[步骤1] 自动捕获 'a（2024）");
    let text = String::from("a1b2 c3");
    let letters: String = captured(&text).collect();
    println!("  letters = {letters}");

    println!("[步骤2] use<> 让返回值不再借用参数");
    let it = {
        let tmp = String::from("临时字符串");
        no_capture(&tmp) // tmp 马上释放，但 it 不依赖它
    };
    println!("  it = {:?}", it.collect::<Vec<_>>());

    println!("[步骤3] use<T>");
    let f = {
        let label = String::from("标签");
        only_type(&label, 42)
    };
    println!("  f() = {}", f());

    println!("[步骤4] use<'a> 选择捕获");
    let outer = String::from("outer");
    let it = {
        let inner = String::from("inner");
        first_only(&outer, &inner)
    };
    println!("  it = {}", it.collect::<String>());

    println!("[步骤5] RPITIT");
    let t = Text("一\n二\n三".into());
    println!("  {:?}", t.lines().collect::<Vec<_>>());
}
