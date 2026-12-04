//! # c11_test_basics：#[test] 与各种断言一次看全
//!
//! 运行程序本身（只打印一点说明）：
//!
//! ```text
//! cargo run -p lab --bin c11_test_basics
//! ```
//!
//! 真正的重点是跑测试（bin 里的 `#[cfg(test)] mod tests` 只在 `cargo test` 时才会编译）：
//!
//! ```text
//! cargo test -p lab --bin c11_test_basics
//! cargo test -p lab --bin c11_test_basics -- --nocapture       # 看到测试里的 println!
//! cargo test -p lab --bin c11_test_basics -- --ignored          # 只跑被 #[ignore] 的（含故意失败的那个）
//! cargo test -p lab --bin c11_test_basics -- --include-ignored  # 全跑
//! cargo test -p lab --bin c11_test_basics can_hold              # 按名字过滤
//! cargo test -p lab --bin c11_test_basics -- --list             # 只列出测试名，不运行
//! ```
//!
//! ## 观察什么
//! - 正常运行时 `main` 只演示被测函数；`cargo test` 时 `main` 不会被执行（测试 harness 自己生成入口）。
//! - 测试按模块路径命名：`tests::larger_can_hold_smaller`。
//! - `--ignored` 里有一个故意失败的测试，用来观察 assert_eq! 失败时 left/right 的输出格式。
//!
//! ## 试着改改
//! 1. 把 `add_two` 的实现改成 `a + 3`，再跑 `cargo test`，观察 `assert_eq!` 的 left/right 失败输出。
//! 2. 把 `Guess::new` 里 `value > 100` 分支的 `panic!` 删掉，观察 `#[should_panic]` 测试报
//!    `test did not panic as expected`。
//! 3. 在 `tests` 模块里写 `#[test] #[should_panic] fn t() -> Result<(), String> { Err("boom".into()) }`，
//!    编译器报错：`functions using #[should_panic] must return ()`。
//! 4. 删掉 `tests` 模块里的 `use super::*;`，会得到 E0425（找不到函数 `add_two` 等）和
//!    E0422（找不到结构体 `Rectangle`）：子模块不会自动看到父模块的名字。

#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    fn can_hold(&self, other: &Rectangle) -> bool {
        self.width > other.width && self.height > other.height
    }
}

fn add_two(a: u64) -> u64 {
    internal_adder(a, 2)
}

// 私有函数：Rust 允许同一文件里的 tests 子模块直接测试它（子模块能访问祖先模块的私有项）。
fn internal_adder(left: u64, right: u64) -> u64 {
    left + right
}

fn greeting(name: &str) -> String {
    format!("你好，{name}！")
}

/// 一个会 panic 的构造函数：值必须在 1..=100
struct Guess {
    value: i32,
}

impl Guess {
    fn new(value: i32) -> Guess {
        if value < 1 {
            panic!("Guess value must be greater than or equal to 1, got {value}.");
        } else if value > 100 {
            panic!("Guess value must be less than or equal to 100, got {value}.");
        }
        Guess { value }
    }

    fn value(&self) -> i32 {
        self.value
    }
}

/// 返回 Result 的函数，适合用 `-> Result<(), E>` 风格的测试
fn parse_pair(s: &str) -> Result<(i32, i32), std::num::ParseIntError> {
    let (a, b) = s.split_once(',').unwrap_or((s, "0"));
    Ok((a.trim().parse()?, b.trim().parse()?))
}

fn average(xs: &[f64]) -> f64 {
    xs.iter().sum::<f64>() / xs.len() as f64
}

fn main() {
    println!("== 1. 被测函数的正常调用 ==");
    let big = Rectangle {
        width: 8,
        height: 7,
    };
    let small = Rectangle {
        width: 5,
        height: 1,
    };
    println!("big.can_hold(&small) = {}", big.can_hold(&small));
    println!("add_two(2) = {}", add_two(2));
    println!("{}", greeting("Rust"));
    println!("Guess::new(50).value() = {}", Guess::new(50).value());
    println!("parse_pair(\"3, 4\") = {:?}", parse_pair("3, 4"));
    println!("parse_pair(\"x\") = {:?}", parse_pair("x"));
    println!("average([0.1, 0.2, 0.3]) = {}", average(&[0.1, 0.2, 0.3]));

    println!("\n== 2. 接下来请运行测试 ==");
    println!("cargo test -p lab --bin c11_test_basics");
    println!("cargo test -p lab --bin c11_test_basics -- --ignored   # 观察失败输出");
}

#[cfg(test)]
mod tests {
    // 子模块默认看不到父模块的名字，`use super::*` 把父模块（含私有项）全部引进来。
    use super::*;

    // ---------- 1. 最基本：assert! ----------
    #[test]
    fn larger_can_hold_smaller() {
        let larger = Rectangle {
            width: 8,
            height: 7,
        };
        let smaller = Rectangle {
            width: 5,
            height: 1,
        };
        assert!(larger.can_hold(&smaller));
    }

    #[test]
    fn smaller_cannot_hold_larger() {
        let larger = Rectangle {
            width: 8,
            height: 7,
        };
        let smaller = Rectangle {
            width: 5,
            height: 1,
        };
        // 反向断言：写成 assert!(!...)
        assert!(!smaller.can_hold(&larger));
    }

    // ---------- 2. assert_eq! / assert_ne! ----------
    #[test]
    fn it_adds_two() {
        // 参数没有"期望值在左"的强制规定，但失败信息里会标 left / right。
        assert_eq!(add_two(2), 4);
        assert_ne!(add_two(2), 5);
    }

    // ---------- 3. 自定义失败信息 ----------
    #[test]
    fn greeting_contains_name() {
        let result = greeting("Carol");
        // 第 2 个起的参数是 format! 风格的格式串
        assert!(
            result.contains("Carol"),
            "问候语里没有名字，实际值是 `{result}`"
        );
    }

    // ---------- 4. 测试 panic：should_panic ----------
    #[test]
    #[should_panic]
    fn greater_than_100_panics_loose() {
        Guess::new(200);
    }

    // expected 是 panic 信息的"子串"匹配，能避免"因别的原因 panic 也算通过"
    #[test]
    #[should_panic(expected = "less than or equal to 100")]
    fn greater_than_100_panics_precise() {
        Guess::new(200);
    }

    // ---------- 5. 测试里用 Result，就能用 ? ----------
    #[test]
    fn parse_pair_ok() -> Result<(), std::num::ParseIntError> {
        let (a, b) = parse_pair("3, 4")?; // 出错时测试失败，并打印 Err 的 Debug
        assert_eq!((a, b), (3, 4));
        Ok(())
    }

    // 想断言“某个调用返回 Err”：不要用 ?，用 assert!(x.is_err()) 或 matches!
    #[test]
    fn parse_pair_err() {
        assert!(parse_pair("x,1").is_err());
    }

    // ---------- 6. matches!：断言枚举/模式 ----------
    #[test]
    fn matches_macro() {
        let r = parse_pair("1,2");
        assert!(matches!(r, Ok((1, 2))));
        // 带守卫
        assert!(matches!(r, Ok((a, _)) if a > 0));
    }

    // ---------- 7. 浮点数：别用 ==，用误差 ----------
    #[test]
    fn float_epsilon() {
        let x = average(&[0.1, 0.2, 0.3]);
        // 0.1 + 0.2 + 0.3 的和未必正好等于 0.6，所以用 abs 差 < epsilon
        assert!((x - 0.2).abs() < f64::EPSILON * 4.0, "x = {x}");
    }

    // ---------- 8. 测私有函数 ----------
    #[test]
    fn internal_works() {
        assert_eq!(internal_adder(2, 2), 4);
    }

    // ---------- 9. 测试里的 println! 默认被捕获 ----------
    #[test]
    fn prints_are_captured() {
        println!("我只有在测试失败或加 --nocapture 时才会被看到");
        assert_eq!(1 + 1, 2);
    }

    // ---------- 10. #[ignore]：默认跳过，需要时 --ignored ----------
    #[test]
    #[ignore = "模拟耗时很久的测试；用 --ignored 或 --include-ignored 运行"]
    fn expensive_test() {
        let sum: u64 = (1..=1_000_000u64).sum();
        assert_eq!(sum, 500_000_500_000);
    }

    #[test]
    #[ignore = "故意失败，用 `-- --ignored` 来观察 assert_eq! 的失败输出"]
    fn deliberately_failing() {
        assert_eq!(add_two(2), 5, "加法不对！");
    }
}
