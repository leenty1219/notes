//! # c09_assert_macros —— assert 家族、unreachable!/todo!/unimplemented!、#[track_caller]、测试里返回 Result
//!
//! 运行演示:`cargo run -p lab --bin c09_assert_macros`
//! 运行文件末尾的测试:`cargo test -p lab --bin c09_assert_macros`
//!
//! 对应文档:docs/ch09-error-handling.md 的「断言与占位宏」「#[track_caller]」「测试里的 Result」三节。
//!
//! ## 观察什么
//! - `assert!` / `assert_eq!` / `assert_ne!` 在 debug 和 release 里**都**检查;
//!   `debug_assert!` 系列只在 debug 构建检查(release 里整个被删掉,表达式也不求值)。
//! - `#[track_caller]` 让 panic 报告"调用者"的位置,而不是函数内部的位置。
//! - 测试函数可以返回 `Result<(), E>`:在函数里直接用 `?`,出错即测试失败。
//!
//! ## 试着改改
//! 1. 用 `cargo run --release -p lab --bin c09_assert_macros` 运行,观察 `debug_assert!` 那一步不再 panic、
//!    副作用(`counter` 自增)也不见了。
//! 2. 去掉 `check_positive` 上的 `#[track_caller]`,看 panic 位置从调用处变成函数内部。
//! 3. 把 `todo!()` 换成 `unimplemented!("原因")`,对比 panic 消息:`not yet implemented` vs `not implemented: 原因`。
//! 4. 在测试 `parses_with_question_mark` 里把 "42" 改成 "x",运行 `cargo test`,看 `Err` 如何让测试失败。

use std::cell::Cell;
use std::panic::{self, AssertUnwindSafe};

fn main() {
    panic::set_hook(Box::new(|info| {
        let loc = info
            .location()
            .map(|l| format!("{}:{}", l.file(), l.line()))
            .unwrap_or_default();
        println!(
            "   [panic] {} @ {loc}",
            info.payload_as_str().unwrap_or("?")
        );
    }));

    step_assert();
    step_debug_assert();
    step_placeholders();
    step_track_caller();
}

fn try_it(label: &str, f: impl FnOnce()) {
    let r = panic::catch_unwind(AssertUnwindSafe(f));
    println!("  {label}: {}", if r.is_err() { "panic" } else { "通过" });
}

fn step_assert() {
    println!("【步骤 1】assert! / assert_eq! / assert_ne!(可附带自定义消息)");
    let a = 2 + 2;
    try_it("assert!(a == 4)", || assert!(a == 4));
    try_it("assert!(a == 5, 自定义消息)", || {
        assert!(a == 5, "a 应该是 5,实际是 {a}")
    });
    try_it("assert_eq!(a, 5)", || assert_eq!(a, 5));
    try_it("assert_eq!(a, 5, 消息)", || {
        assert_eq!(a, 5, "加法坏了?a={a}")
    });
    try_it("assert_ne!(a, 4)", || assert_ne!(a, 4));
    // assert_eq! 要求两边都 PartialEq + Debug,失败时会打印 left / right 两个值
    // 浮点比较别用 assert_eq!,用误差:
    let f = 0.1 + 0.2;
    try_it("assert_eq!(0.1+0.2, 0.3)", || assert_eq!(f, 0.3));
    try_it("assert!((f-0.3).abs() < 1e-9)", || {
        assert!((f - 0.3_f64).abs() < 1e-9)
    });
    // matches! 让断言可以写模式
    let v = Some(3);
    try_it("assert!(matches!(v, Some(n) if n > 2))", || {
        assert!(matches!(v, Some(n) if n > 2))
    });
}

fn step_debug_assert() {
    println!("【步骤 2】debug_assert!:只在 debug 构建里生效");
    let counter = Cell::new(0);
    // 注意:release 构建里这整条语句被优化掉,counter 不会自增 —— 所以断言里不要放有副作用的代码!
    try_it("debug_assert!(含副作用)", || {
        debug_assert!({
            counter.set(counter.get() + 1);
            false
        });
    });
    println!(
        "  counter = {}(debug 下是 1;release 下是 0)  cfg!(debug_assertions) = {}",
        counter.get(),
        cfg!(debug_assertions)
    );
    // 典型用途:检查"昂贵但有价值"的不变量,例如排序后的 Vec 确实有序
    let v = [1, 2, 3];
    debug_assert!(v.is_sorted(), "binary_search 的前提是有序");
    debug_assert_eq!(v.len(), 3);
    debug_assert_ne!(v.len(), 0);
}

#[derive(Debug)]
enum Op {
    Add,
    Sub,
    Mul,
}

fn apply(op: Op, a: i32, b: i32) -> i32 {
    match op {
        Op::Add => a + b,
        Op::Sub => a - b,
        // todo!():正在开发中的占位,类型是 `!`,所以能通过编译。运行到会 panic: not yet implemented
        Op::Mul => todo!(),
    }
}

fn unimpl(kind: u8) -> &'static str {
    match kind {
        0 => "零",
        // unimplemented!():"这个分支故意不支持"(与 todo 的区别是语气:不是"还没写",而是"不打算写")
        1 => unimplemented!("kind=1 暂不支持"),
        // unreachable!():"逻辑上不可能到达";到达了就是 bug
        n if n >= 2 => unreachable!("kind 只可能是 0 或 1,实际 {n}"),
        _ => "其他",
    }
}

fn step_placeholders() {
    println!("【步骤 3】todo! / unimplemented! / unreachable!");
    println!("  Add => {}", apply(Op::Add, 1, 2));
    println!("  Sub => {}", apply(Op::Sub, 1, 2));
    try_it("apply(Mul) -> todo!()", || {
        apply(Op::Mul, 1, 2);
    });
    println!("  0 => {}", unimpl(0));
    try_it("unimpl(1)", || {
        unimpl(1);
    });
    try_it("unimpl(9)", || {
        unimpl(9);
    });
    // unreachable_unchecked 是 unsafe:真到了就是未定义行为,极少使用
}

/// 被 #[track_caller] 标注后,函数里 panic 的"位置"报告成**调用者**的位置
#[track_caller]
fn check_positive(n: i32) -> i32 {
    if n <= 0 {
        panic!("需要正数,得到 {n}");
    }
    n
}

/// 没有 #[track_caller]:panic 报告的是函数内部的位置
fn check_positive_plain(n: i32) -> i32 {
    if n <= 0 {
        panic!("需要正数,得到 {n}");
    }
    n
}

#[track_caller]
fn whereami() -> &'static std::panic::Location<'static> {
    std::panic::Location::caller() // 也可以主动取调用者位置,用于日志/错误
}

fn step_track_caller() {
    println!("【步骤 4】#[track_caller]");
    try_it(
        "check_positive(-1)(带 track_caller,位置指向本函数这一行)",
        || {
            check_positive(-1);
        },
    );
    try_it("check_positive_plain(-1)(位置指向函数内部)", || {
        check_positive_plain(-1);
    });
    let loc = whereami();
    println!("  whereami() 报告的是调用处: {}:{}", loc.file(), loc.line());
    // 标准库的 unwrap / expect / 索引 都带 #[track_caller],所以 panic 位置是你的代码而不是标准库
}

// ---------- 测试:cargo test -p lab --bin c09_assert_macros ----------

#[cfg(test)]
mod tests {
    use std::num::ParseIntError;

    // 测试函数可以返回 Result<(), E>,E: Debug。返回 Err 即测试失败,函数体里就能用 ?
    #[test]
    fn parses_with_question_mark() -> Result<(), ParseIntError> {
        let n: i32 = "42".parse()?;
        assert_eq!(n, 42);
        Ok(())
    }

    #[test]
    fn boxed_dyn_error_is_fine_too() -> Result<(), Box<dyn std::error::Error>> {
        let n: u8 = "7".parse()?;
        let f: f64 = "2.5".parse()?;
        assert!((f * f64::from(n) - 17.5).abs() < 1e-9);
        Ok(())
    }

    // 期望 panic:#[should_panic] 可以限定消息里包含的片段,避免"因为别的原因 panic 也算通过"
    #[test]
    #[should_panic(expected = "需要正数")]
    fn negative_panics() {
        super::check_positive(-5);
    }

    // 注意:返回 Result 的测试不能同时用 #[should_panic];想断言 Err,用 assert!(matches!(..)) 或 unwrap_err()
    #[test]
    fn err_case() {
        let e = "x".parse::<i32>().unwrap_err();
        assert_eq!(e.to_string(), "invalid digit found in string");
    }
}
