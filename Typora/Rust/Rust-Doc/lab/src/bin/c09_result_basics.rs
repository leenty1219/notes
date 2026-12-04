//! # c09_result_basics —— Result<T, E>:match 处理、按错误种类分流、unwrap/expect、let else
//!
//! 运行:`cargo run -p lab --bin c09_result_basics`
//!
//! 对应官方:ch09-02 的 Recoverable Errors with Result / Matching on Different Errors /
//! Alternatives to Using match / Shortcuts for Panic on Error。
//! 对应文档:docs/ch09-error-handling.md 的「Result」一节。
//!
//! ## 观察什么
//! - 打开不存在的文件得到 `ErrorKind::NotFound`,按种类做不同的恢复(创建 / 放弃)。
//! - `unwrap_or_else(|e| ...)` 取代嵌套的 match,代码更平。
//! - `unwrap` 与 `expect` 的 panic 消息差别(`expect` 带你的话)。
//! - `let ... else` 在失败时提前 return,成功时让变量留在外层作用域。
//!
//! ## 试着改改
//! 1. 把 `step_parse_errors` 里的 `_ => "其他..."` 兜底分支删掉,看 **E0004**(非穷尽匹配:
//!    `IntErrorKind` 标了 `#[non_exhaustive]`,标准库以后可能新增变体,所以必须写 `_`)。
//! 2. 把 `let Ok(n) = "x".parse::<i32>() else { ... }` 的 else 块里的 `return` 去掉,
//!    看 **E0308**:`let else` 的 else 分支必须发散(return / break / continue / panic)。
//! 3. 给 `Result<i32, String>` 的某个值调用 `.unwrap()` 而 E 没有实现 `Debug`(换成自定义 struct),
//!    看 **E0277**:unwrap 要求 `E: Debug` 才能在 panic 消息里打印错误。
//! 4. 把 `std::env::temp_dir().join(...)` 换成一个只读目录(如 `/`),观察 `PermissionDenied` 分支。

use std::fs::{self, File};
use std::io::{self, ErrorKind};
use std::num::ParseIntError;
use std::panic::{self, AssertUnwindSafe};
use std::path::PathBuf;

fn main() {
    panic::set_hook(Box::new(|info| {
        println!("   [panic 钩子] {}", info.payload_as_str().unwrap_or("?"));
    }));

    let dir = std::env::temp_dir().join("lab_c09_result_basics");
    let _ = fs::remove_dir_all(&dir); // 清理上次遗留(忽略错误:目录可能不存在)
    fs::create_dir_all(&dir).expect("无法创建临时目录");

    step_result_shape();
    step_match_kind(&dir);
    step_closure_style(&dir);
    step_unwrap_expect(&dir);
    step_unwrap_family();
    step_let_else();
    step_parse_errors();
    step_if_let_and_is();

    let _ = fs::remove_dir_all(&dir); // 清理
}

fn step_result_shape() {
    println!("【步骤 1】Result 的形状:Ok(T) 或 Err(E),类型都写进签名");
    // enum Result<T, E> { Ok(T), Err(E) }  —— Ok/Err 已在 prelude 里,不需要 Result:: 前缀
    let a: Result<u32, String> = Ok(3);
    let b: Result<u32, String> = Err("坏了".to_string());
    println!("  a={a:?} b={b:?}");
    println!("  is_ok={} is_err={}", a.is_ok(), b.is_err());

    // File::open 的返回类型是 Result<File, io::Error>:编译器强迫你正视"可能失败"
    let r = File::open("/definitely/not/exist.txt");
    match &r {
        Ok(_) => println!("  居然打开了?"),
        Err(e) => println!("  打开失败: {e}  | kind={:?}", e.kind()),
    }
    // #[must_use]:丢掉 Result 不处理会收到警告 —— 所以才有下面这个"明确忽略"的写法
    let _ = fs::remove_file("/definitely/not/exist.txt");
}

fn step_match_kind(dir: &std::path::Path) {
    println!("【步骤 2】match 按 ErrorKind 分流(书里的 hello.txt 例子)");
    let path = dir.join("hello.txt");

    let f = match File::open(&path) {
        Ok(file) => file,
        Err(error) => match error.kind() {
            // 不存在 → 尝试创建
            ErrorKind::NotFound => match File::create(&path) {
                Ok(fc) => {
                    println!(
                        "  文件不存在,已创建 {}",
                        path.file_name().unwrap().to_string_lossy()
                    );
                    fc
                }
                Err(e) => panic!("创建失败: {e:?}"),
            },
            // 其他种类:原样 panic
            _ => panic!("打开文件出问题: {error:?}"),
        },
    };
    drop(f);
    println!(
        "  第二次打开 => {}",
        if File::open(&path).is_ok() {
            "成功"
        } else {
            "失败"
        }
    );
}

fn step_closure_style(dir: &std::path::Path) {
    println!("【步骤 3】用 unwrap_or_else + 闭包,去掉嵌套 match");
    let path = dir.join("hello2.txt");
    // 效果和上一步相同,但更扁平(书里 ch09-02 的 "Alternatives to Using match")
    let _file = File::open(&path).unwrap_or_else(|error| {
        if error.kind() == ErrorKind::NotFound {
            File::create(&path).unwrap_or_else(|error| {
                panic!("创建失败: {error:?}");
            })
        } else {
            panic!("打开失败: {error:?}");
        }
    });
    println!("  hello2.txt 已准备好:{}", path.exists());
}

fn step_unwrap_expect(dir: &std::path::Path) {
    println!("【步骤 4】unwrap 与 expect:出错就 panic");
    let missing: PathBuf = dir.join("nope.txt");
    // 两者 panic 消息的差别:expect 把你的话放在前面,更好 grep
    let r1 = panic::catch_unwind(AssertUnwindSafe(|| File::open(&missing).unwrap()));
    let r2 = panic::catch_unwind(AssertUnwindSafe(|| {
        File::open(&missing).expect("nope.txt 应该由安装脚本提前创建")
    }));
    println!(
        "  unwrap 与 expect 都 panic 了吗? {} {}",
        r1.is_err(),
        r2.is_err()
    );

    // 约定俗成:expect 的消息写"为什么我认为这里不会失败"(陈述不变量),而不是"这里失败了"
    //   好:  .expect("配置文件由 build.rs 生成,必定存在")
    //   差:  .expect("failed to open file")   // 复述了错误本身,没有新信息
    let home = std::env::var("HOME").expect("HOME 环境变量在 macOS/Linux 下总是存在");
    println!("  HOME 长度 = {}", home.len());
}

fn step_unwrap_family() {
    println!("【步骤 5】unwrap 家族:不 panic 的几个兄弟");
    let bad: Result<i32, ParseIntError> = "abc".parse::<i32>();
    let good: Result<i32, ParseIntError> = "5".parse::<i32>();
    println!(
        "  unwrap_or(0)         : {} / {}",
        bad.clone().unwrap_or(0),
        good.clone().unwrap_or(0)
    );
    // unwrap_or 的参数会"提前求值";构造贵的默认值用 unwrap_or_else(惰性)
    println!(
        "  unwrap_or_else(|e|…) : {}",
        bad.clone().unwrap_or_else(|e| e.to_string().len() as i32)
    );
    println!(
        "  unwrap_or_default()  : {}",
        bad.clone().unwrap_or_default()
    ); // i32::default() == 0
    println!(
        "  ok()                 : {:?} / {:?}",
        bad.clone().ok(),
        good.clone().ok()
    );
    println!(
        "  err()                : {:?}",
        bad.clone().err().map(|e| e.to_string())
    );
    println!(
        "  expect_err           : {}",
        bad.clone().expect_err("应该是 Err").kind() == &std::num::IntErrorKind::InvalidDigit
    );
    // unwrap_err:对 Ok 调用会 panic,常用于测试
    println!("  unwrap_err           : {}", bad.unwrap_err());
}

fn step_let_else() {
    println!("【步骤 6】let ... else:成功就绑定,失败就提前退出");
    fn parse_pair(s: &str) -> Option<(i32, i32)> {
        let Some((a, b)) = s.split_once(',') else {
            println!("  {s:?}: 缺少逗号");
            return None; // else 分支必须"发散"
        };
        let Ok(a) = a.trim().parse::<i32>() else {
            println!("  {s:?}: 左边不是整数");
            return None;
        };
        let Ok(b) = b.trim().parse::<i32>() else {
            println!("  {s:?}: 右边不是整数");
            return None;
        };
        Some((a, b)) // a、b 在 let else 之外依然可用 —— 这是它比 if let 好的地方
    }
    for s in ["1, 2", "12", "x,2", "1,y"] {
        println!("  parse_pair({s:?}) = {:?}", parse_pair(s));
    }
}

fn step_parse_errors() {
    println!("【步骤 7】按错误种类做不同处理:ParseIntError 的 kind()");
    use std::num::IntErrorKind::*;
    for s in ["42", "", "x1", "300", "-300"] {
        match s.parse::<i8>() {
            Ok(n) => println!("  {s:?} => 成功 {n}"),
            Err(e) => {
                let hint = match e.kind() {
                    Empty => "空字符串",
                    InvalidDigit => "含非法字符",
                    PosOverflow => "太大了(超过 i8::MAX)",
                    NegOverflow => "太小了(低于 i8::MIN)",
                    _ => "其他(IntErrorKind 是 non_exhaustive)",
                };
                println!("  {s:?} => 失败:{hint}");
            }
        }
    }
}

fn step_if_let_and_is() {
    println!("【步骤 8】if let / is_ok_and / matches!");
    let r: Result<u32, io::Error> = Ok(7);
    if let Ok(n) = &r {
        println!("  if let Ok(n) = &r => {n}");
    }
    println!("  is_ok_and(>5) = {}", r.as_ref().is_ok_and(|n| *n > 5));
    println!("  matches!      = {}", matches!(r, Ok(n) if n % 2 == 1));
    let e: Result<u32, io::Error> = Err(io::Error::new(ErrorKind::TimedOut, "超时"));
    println!(
        "  is_err_and(TimedOut) = {}",
        e.as_ref().is_err_and(|e| e.kind() == ErrorKind::TimedOut)
    );
}
