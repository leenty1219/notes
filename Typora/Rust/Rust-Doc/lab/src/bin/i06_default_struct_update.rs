//! # i06_default_struct_update：`Default` 与结构体更新语法 `..`
//!
//! 运行：`cargo run -p lab --bin i06_default_struct_update`
//!
//! 观察输出：
//! - 第 1 节：`#[derive(Default)]` 给每个字段取各自类型的默认值（0 / false / "" / None / 空 Vec）；
//! - 第 2 节：`Config { port: 9000, ..Default::default() }`：只写想改的字段，其余用默认；
//! - 第 3 节：手写 `impl Default`（默认值不是全 0 时）；枚举用 `#[default]` 标注默认变体；
//! - 第 4 节：`..other` 也可以用现有实例，注意它会 **move** 非 Copy 字段；
//! - 第 5 节：`Default` 是组合的：嵌套结构体、`Option<T>`、`Vec<T>`、元组、数组也都有 `Default`；
//! - 第 6 节：`Option::unwrap_or_default`、`mem::take` 依赖 `Default`。
//!
//! ## 试着改改
//! 1. 给第 1 节的 `Plain` 增加字段 `h: Handler`，并在文件里加 `#[derive(Debug)] struct Handler;`（不 derive Default）
//!    → 编译错误 E0277（the trait bound `Handler: Default` is not satisfied），
//!    编译器还会建议 "consider annotating `Handler` with `#[derive(Default)]`"。
//! 2. 把 `Mode` 里的 `#[default]` 删掉但保留 `derive(Default)`
//!    → 编译错误 E0665（`#[derive(Default)]` on enum with no `#[default]`）。
//! 3. 第 4 节：取消注释 `println!("{:?}", a.tags);`
//!    → 编译错误 E0382（borrow of moved value: `a.tags`）；而 `a.name`、`a.retries` 仍可用。
//! 4. 给 `Config` 的 derive 加上 `Default`，并删掉手写的 `impl Default for Config`
//!    → 能编译；输出里的默认值变成 `name: ""`、`port: 0`、`retries: 0`：derive 只会逐字段取类型默认值。

use std::collections::HashMap;

// ============ 1. derive(Default) ============
#[derive(Debug, Default)]
#[allow(dead_code)] // 只为打印默认值
struct Plain {
    n: i32,
    f: f64,
    b: bool,
    c: char,
    s: String,
    o: Option<u8>,
    v: Vec<i32>,
    m: HashMap<String, i32>,
    t: (i32, bool),
    a: [u8; 3],
}

// ============ 2. 结构体更新语法 ============
#[derive(Debug, Clone, PartialEq)]
struct Config {
    name: String,
    port: u16,
    retries: u32,
    verbose: bool,
    tags: Vec<String>,
}

// ============ 3. 手写 Default：默认值不是"全零" ============
impl Default for Config {
    fn default() -> Self {
        Config {
            name: "app".to_string(),
            port: 8080,
            retries: 3,
            verbose: false,
            tags: Vec::new(),
        }
    }
}

// 枚举：#[default] 标在单元变体上（Rust 1.62+）
#[derive(Debug, Default, Clone, Copy, PartialEq)]
enum Mode {
    Fast,
    #[default]
    Normal,
    Safe,
}

// 嵌套：外层 derive(Default) 会调用内层的 Default
#[derive(Debug, Default)]
#[allow(dead_code)] // 字段只通过 Debug 打印
struct Outer {
    config: Config,
    mode: Mode,
    extra: Option<Config>,
}

fn main() {
    println!("== 1. derive(Default) ==");
    println!("{:?}", Plain::default());

    println!("\n== 2. ..Default::default() ==");
    let c1 = Config {
        port: 9000,
        verbose: true,
        ..Default::default()
    };
    println!("{c1:?}");
    // 等价写法（啰嗦）：先 default() 再逐个赋值。clippy 会提示改用 `..Default::default()`
    // （lint 名 field_reassign_with_default），这里是故意对照，所以 allow。
    #[allow(clippy::field_reassign_with_default)]
    let c2 = {
        let mut c = Config::default();
        c.port = 9000;
        c.verbose = true;
        c
    };
    assert_eq!(c1, c2);

    println!("\n== 3. 手写 Default 与 #[default] 枚举 ==");
    println!("Config::default() = {:?}", Config::default());
    println!("Mode::default()   = {:?}", Mode::default());
    let m: Mode = Default::default(); // 靠类型推断
    println!("let m: Mode = Default::default() → {m:?}");
    // 其他变体：
    let _ = (Mode::Fast, Mode::Safe);

    println!("\n== 4. ..旧实例（会 move 非 Copy 字段）==");
    let a = Config {
        name: "a".to_string(),
        tags: vec!["x".to_string()],
        ..Default::default()
    };
    // 这里只指定了 name；tags / port / ... 从 a 取。
    // name 被我们覆盖了，所以 a.name 没被 move；但 a.tags 是 Vec，被 move 进 b。
    let b = Config {
        name: "b".to_string(),
        ..a
    };
    println!("b = {b:?}");
    println!(
        "a.name 仍然可用：{}  a.retries（Copy）仍可用：{}",
        a.name, a.retries
    );
    // println!("{:?}", a.tags);  // 编译不过 E0382：a.tags 已被 move

    println!("\n== 5. 组合 ==");
    println!("{:#?}", Outer::default());

    println!("\n== 6. 依赖 Default 的其他 API ==");
    let none: Option<i32> = "x".parse().ok(); // 解析失败 → None
    println!("unwrap_or_default = {:?}", none.unwrap_or_default());
    let mut buf = vec![1, 2, 3];
    let taken = std::mem::take(&mut buf); // 用 Vec::default() 换出
    println!("take 后 buf={buf:?} taken={taken:?}");
    let mut counts: HashMap<char, u32> = HashMap::new();
    for ch in "hello".chars() {
        *counts.entry(ch).or_default() += 1; // or_default：没有就 u32::default()=0
    }
    let mut pairs: Vec<_> = counts.into_iter().collect();
    pairs.sort();
    println!("字符计数 = {pairs:?}");
}
