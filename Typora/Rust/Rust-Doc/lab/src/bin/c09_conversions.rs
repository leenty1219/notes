//! # c09_conversions —— Result / Option 互转与组合子速查(每个方法一行输出)
//!
//! 运行:`cargo run -p lab --bin c09_conversions`
//!
//! 对应文档:docs/ch09-error-handling.md 的「Result 与 Option 的转换表」一节。
//!
//! ## 观察什么
//! - 每一行输出格式是 `表达式 => 结果`,可以直接当"备忘表"使用。
//! - `collect::<Result<Vec<_>, _>>()` 遇到第一个 Err 就**短路**;`partition` 则分成两堆都保留。
//! - `transpose` 在 `Option<Result<T,E>>` 与 `Result<Option<T>,E>` 之间翻转。
//!
//! ## 试着改改
//! 1. 把 `ok_or_else(|| ...)` 换成 `ok_or(expensive())`,在 `expensive` 里加 `println!`,
//!    观察"即使 Some 也会被调用"(急切求值)。
//! 2. 对 `Result<i32, String>` 调用 `.map(|x| x.len())`,看 **E0599**(i32 没有 len)。
//! 3. 把 `collect::<Result<Vec<i32>, _>>()` 去掉类型标注,看 **E0283**(类型标注缺失)。
//! 4. 对 `Some(5)` 调用 `.unwrap_or_default()` 与 `None::<String>.unwrap_or_default()`,感受 Default 的作用。
// 演示用:这里故意写成"不够简洁"的形式(map + and_then、or_else 闭包等)来展示各个方法,所以关掉对应的 clippy 提示
#![allow(
    clippy::unnecessary_lazy_evaluations,
    clippy::unnecessary_map_on_constructor,
    clippy::manual_ok_or,
    clippy::option_map_or_none,
    clippy::bind_instead_of_map,
    clippy::unnecessary_literal_unwrap,
    clippy::map_flatten
)]

use std::num::ParseIntError;

/// 打印 `表达式 => 值` 的小宏(只为了让输出对齐、少写重复代码)
macro_rules! show {
    ($e:expr) => {
        println!("  {:<58} => {:?}", stringify!($e), $e)
    };
}

fn main() {
    step_option_to_result();
    step_result_to_option();
    step_map_family();
    step_and_then();
    step_default_family();
    step_transpose_flatten();
    step_collect();
    step_iter_adapters();
    step_misc();
}

fn step_option_to_result() {
    println!("【步骤 1】Option → Result:补上「为什么没有值」");
    let some: Option<i32> = Some(5);
    let none: Option<i32> = None;
    show!(some.ok_or("没有值"));
    show!(none.ok_or("没有值"));
    // ok_or 的参数是急切求值;错误值构造有成本时用 ok_or_else
    show!(none.ok_or_else(|| format!("缺失 #{}", 42)));
}

fn step_result_to_option() {
    println!("【步骤 2】Result → Option:丢弃另一侧");
    let ok: Result<i32, String> = Ok(1);
    let err: Result<i32, String> = Err("boom".into());
    show!(ok.clone().ok());
    show!(err.clone().ok());
    show!(ok.clone().err());
    show!(err.clone().err());
}

fn step_map_family() {
    println!("【步骤 3】map 家族:改里面的值 / 改错误");
    let ok: Result<i32, String> = Ok(2);
    let err: Result<i32, String> = Err("boom".into());
    show!(ok.clone().map(|x| x * 10));
    show!(err.clone().map(|x| x * 10));
    show!(ok.clone().map_err(|e| e.len()));
    show!(err.clone().map_err(|e| e.len()));
    show!(ok.clone().map_or(-1, |x| x + 1));
    show!(err.clone().map_or(-1, |x| x + 1));
    show!(err.clone().map_or_else(|e| e.len() as i32, |x| x + 1));
    show!(Some(3).map(|x| x + 1));
    show!(Some(3).filter(|x| x % 2 == 0));
    show!(Some(3).is_some_and(|x| x > 2));
    show!(Some(3).zip(Some('a')));
    show!(Some(3).xor(None::<i32>));
    show!(Some(3).or(Some(9)));
    show!(None.or(Some(9)));
    show!(None::<i32>.or_else(|| Some(1)));
    show!(Some(3).and(Some("x")));
}

fn step_and_then() {
    println!("【步骤 4】and_then(flat_map):下一步本身也会失败");
    fn half(x: i32) -> Result<i32, String> {
        if x % 2 == 0 {
            Ok(x / 2)
        } else {
            Err(format!("{x} 是奇数"))
        }
    }
    show!(Ok::<i32, String>(8).and_then(half).and_then(half));
    show!(Ok::<i32, String>(6).and_then(half).and_then(half));
    show!(
        "12".parse::<i32>()
            .map_err(|e| e.to_string())
            .and_then(half)
    );
    // 对比 map:返回 Result<Result<..>> 套娃
    show!(Ok::<i32, String>(8).map(half));
    show!(Ok::<i32, String>(8).map(half).and_then(|r| r));
    // or_else:Err 时尝试恢复
    show!(Err::<i32, &str>("x").or_else(|_| Ok::<i32, &str>(0)));
    // Option 的 and_then
    show!(Some("42").and_then(|s| s.parse::<i32>().ok()));
}

fn step_default_family() {
    println!("【步骤 5】取值并给默认值");
    let bad: Result<i32, ParseIntError> = "x".parse();
    show!(bad.clone().unwrap_or(-1));
    show!(bad.clone().unwrap_or_else(|_| -2));
    show!(bad.clone().unwrap_or_default());
    show!(None::<String>.unwrap_or_default());
    show!(None::<Vec<i32>>.unwrap_or_default());
    show!(Some(5).unwrap_or_default());
    let mut cache: Option<Vec<i32>> = None;
    cache.get_or_insert_with(Vec::new).push(1);
    show!(cache);
    // take / replace / insert:改 Option 本身
    let mut slot = Some(1);
    let taken = slot.take(); // 取走,原位置变 None
    show!(taken);
    show!(slot);
    let old = slot.replace(9);
    show!(old);
    show!(slot);
    // as_ref / as_mut / as_deref:不夺取所有权地"看一眼"
    let name: Option<String> = Some("rust".to_string());
    show!(name.as_deref()); // Option<String> -> Option<&str>
    show!(name.as_ref().map(|s| s.len()));
    show!(name.is_some()); // name 仍然可用
}

fn step_transpose_flatten() {
    println!("【步骤 6】transpose / flatten:嵌套的翻转与压平");
    let a: Option<Result<i32, String>> = Some(Ok(1));
    let b: Option<Result<i32, String>> = Some(Err("e".into()));
    let c: Option<Result<i32, String>> = None;
    show!(a.clone().transpose()); // Result<Option<i32>, String>
    show!(b.clone().transpose());
    show!(c.clone().transpose());
    // 典型场景:可选的字符串字段,有就解析,没有就是 None,解析失败才算错误
    fn parse_opt(s: Option<&str>) -> Result<Option<u16>, ParseIntError> {
        s.map(str::parse::<u16>).transpose()
    }
    show!(parse_opt(Some("8080")));
    show!(parse_opt(None));
    show!(parse_opt(Some("abc")).map_err(|e| e.to_string()));
    // flatten
    show!(Some(Some(1)).flatten());
    show!(Some(None::<i32>).flatten());
}

fn step_collect() {
    println!("【步骤 7】collect 成 Result / Option:全成功才成功");
    let good = ["1", "2", "3"];
    let bad = ["1", "x", "3", "y"];
    show!(
        good.iter()
            .map(|s| s.parse::<i32>())
            .collect::<Result<Vec<_>, _>>()
    );
    // 遇到第一个 Err 就停,不会继续处理后面的
    show!(
        bad.iter()
            .map(|s| s.parse::<i32>())
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())
    );
    show!(
        good.iter()
            .map(|s| s.parse::<i32>().ok())
            .collect::<Option<Vec<_>>>()
    );
    show!(
        bad.iter()
            .map(|s| s.parse::<i32>().ok())
            .collect::<Option<Vec<_>>>()
    );
    // 求和也可以:sum::<Result<i32, _>>()
    show!(
        good.iter()
            .map(|s| s.parse::<i32>())
            .sum::<Result<i32, _>>()
    );
    show!(
        bad.iter()
            .map(|s| s.parse::<i32>())
            .sum::<Result<i32, _>>()
            .map_err(|e| e.to_string())
    );
    // 想"全部处理,成功失败分开保存":partition
    let (oks, errs): (Vec<_>, Vec<_>) = bad
        .iter()
        .map(|s| s.parse::<i32>())
        .partition(Result::is_ok);
    let oks: Vec<i32> = oks.into_iter().map(Result::unwrap).collect();
    let errs: Vec<String> = errs
        .into_iter()
        .map(|e| e.unwrap_err().to_string())
        .collect();
    println!(
        "  {:<58} => oks={oks:?} errs={errs:?}",
        "partition(Result::is_ok)"
    );
}

fn step_iter_adapters() {
    println!("【步骤 8】在迭代器里处理 Result");
    let items = ["1", "x", "3", "y", "5"];
    // 只要成功的:flatten / filter_map(Result::ok)
    show!(
        items
            .iter()
            .map(|s| s.parse::<i32>())
            .flatten()
            .collect::<Vec<_>>()
    );
    show!(
        items
            .iter()
            .filter_map(|s| s.parse::<i32>().ok())
            .collect::<Vec<_>>()
    );
    show!(items.iter().flat_map(|s| s.parse::<i32>()).sum::<i32>());
    // try_fold:带短路的 fold
    show!(
        items
            .iter()
            .take(1)
            .try_fold(0i32, |acc, s| s.parse::<i32>().map(|n| acc + n))
    );
    show!(
        items
            .iter()
            .try_fold(0i32, |acc, s| s.parse::<i32>().map(|n| acc + n))
            .map_err(|e| e.to_string())
    );
    // 遇到错误时带上"是哪个元素"的上下文
    let r: Result<Vec<i32>, String> = items
        .iter()
        .enumerate()
        .map(|(i, s)| {
            s.parse::<i32>()
                .map_err(|e| format!("第 {i} 项 {s:?}: {e}"))
        })
        .collect();
    show!(r);
    // inspect_err:只看一眼错误(日志),不改变结果
    let res: Result<i32, String> = Err("磁盘满".into());
    let res = res.inspect_err(|e| println!("    (日志)出错了: {e}"));
    show!(res);
}

fn step_misc() {
    println!("【步骤 9】其他实用小方法");
    let r: Result<i32, String> = Ok(3);
    show!(r.iter().count()); // Result 也能当 0 或 1 个元素的迭代器
    show!(r.as_ref().ok());
    show!(r.as_ref().map(|x| x + 1));
    show!(r.clone().is_ok_and(|x| x > 2));
    show!(r.clone().unwrap_or_else(|e| e.len() as i32));
    show!(r.clone().expect("不会 panic"));
    show!(Ok::<Option<i32>, String>(Some(1)).transpose());
    show!(Some(4).ok_or("x").map(|n| n * 2));
    show!(Option::<i32>::None.is_none());
    show!(Some(3) > None);
    show!(Some(3) > Some(2));
    show!(Ok::<i32, i32>(1) < Err(0)); // Ok < Err(派生的 Ord 按变体声明顺序)
}
