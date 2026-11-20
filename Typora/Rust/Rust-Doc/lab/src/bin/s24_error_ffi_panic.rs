//! # s24_error_ffi_panic：Error trait、source 链、downcast、CString/CStr、catch_unwind/set_hook、Termination
//!
//! 运行：`cargo run -p lab --bin s24_error_ffi_panic`
//! 观察：
//!   - 自定义错误类型：`Display + Debug + Error`；`source()` 形成错误链；沿链走到根因。
//!   - `Box<dyn Error + Send + Sync>`：`?` 自动装箱；`downcast_ref` 取回具体类型；`From<&str>`。
//!   - `CString::new`（遇内部 `\0` 失败）与 `CStr::from_bytes_with_nul`；调用 libc 的 `strlen`（`extern "C"`）。
//!   - `panic::catch_unwind` 抓 panic、`set_hook` 自定义信息、`panic_any` 带任意载荷、`resume_unwind`、`Location`。
//!   - `#[track_caller]` 让 panic/Location 指向调用者。
//!   - 为避免 panic 信息污染输出，演示里把 hook 替换成「只记录」的闭包。
//!
//! 试着改改：
//! 1. 把 `impl Error for ConfigError` 里的 `source()` 删掉：错误链在第一层就断了（`source()` 默认 None）。
//! 2. 去掉调用 `strlen`/`abs` 的 `unsafe { ... }` 外壳：E0133 call to unsafe function（外部函数默认 unsafe）。
//! 3. 把 `catch_unwind` 里的闭包捕获一个 `&mut` 变量，不加 `AssertUnwindSafe`：E0277 the type `&mut ..` may not be safely transferred across an unwind boundary。
//! 4. 把 `CString::new("a\0b")` 的 unwrap 保留：panic（NulError）；本例用 `is_err()` 展示。
//! 5. 在 Cargo profile 里设 `panic = "abort"`（只在你的副本里试）：`catch_unwind` 抓不到，进程直接 abort。

use std::any::Any;
use std::error::Error;
use std::ffi::{CStr, CString, c_char, c_int};
use std::fmt;
use std::num::ParseIntError;
use std::panic::{self, AssertUnwindSafe, Location};
use std::process::{ExitCode, Termination};
use std::sync::Mutex;

// ---------- 1. 自定义错误 + 错误链 ----------
#[derive(Debug)]
enum ConfigError {
    Missing(&'static str),
    BadNumber {
        key: &'static str,
        source: ParseIntError,
    },
}
impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConfigError::Missing(k) => write!(f, "缺少配置项 {k}"),
            ConfigError::BadNumber { key, .. } => write!(f, "配置项 {key} 不是合法数字"), // 不重复 source 的文字
        }
    }
}
impl Error for ConfigError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            ConfigError::BadNumber { source, .. } => Some(source),
            ConfigError::Missing(_) => None,
        }
    }
}

#[derive(Debug)]
struct AppError {
    context: String,
    cause: ConfigError,
}
impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "启动失败（{}）", self.context)
    }
}
impl Error for AppError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(&self.cause)
    }
}

fn read_port(s: Option<&'static str>) -> Result<u16, ConfigError> {
    let s = s.ok_or(ConfigError::Missing("port"))?;
    let n: u32 = s.parse().map_err(|source| ConfigError::BadNumber {
        key: "port",
        source,
    })?;
    Ok(n as u16)
}

fn start(s: Option<&'static str>) -> Result<u16, AppError> {
    read_port(s).map_err(|cause| AppError {
        context: "读取端口".into(),
        cause,
    })
}

fn print_chain(e: &dyn Error) {
    println!("  错误：{e}");
    let mut cur = e.source();
    let mut depth = 1;
    while let Some(c) = cur {
        println!("  {}└ 原因：{c}", "  ".repeat(depth));
        cur = c.source();
        depth += 1;
    }
}

// ---------- 2. Box<dyn Error + Send + Sync> ----------
fn dynamic(case: u8) -> Result<i32, Box<dyn Error + Send + Sync>> {
    match case {
        0 => Ok("42".parse::<i32>()?), // ParseIntError → Box<dyn Error>（? 自动 From）
        1 => Err("一个字符串错误".into()), // From<&str>
        2 => Err(format!("格式化错误 {}", case).into()), // From<String>
        _ => Err(Box::new(ConfigError::Missing("case"))),
    }
}

// ---------- 3. FFI ----------
unsafe extern "C" {
    // libc 的 strlen（Rust 标准库已链接 libc，无需额外配置）
    fn strlen(s: *const c_char) -> usize;
    fn abs(x: c_int) -> c_int;
}

// ---------- 4. track_caller ----------
#[track_caller]
fn where_am_i() -> &'static Location<'static> {
    Location::caller() // 返回「调用 where_am_i 的那一行」，不是这里
}

// ---------- 5. 自定义 Termination ----------
struct Outcome(bool);
impl Termination for Outcome {
    fn report(self) -> ExitCode {
        if self.0 {
            ExitCode::SUCCESS
        } else {
            ExitCode::from(3)
        }
    }
}

fn main() -> ExitCode {
    println!("== 1. 错误链：source() ==");
    for input in [Some("8080"), None, Some("abc")] {
        match start(input) {
            Ok(p) => println!("  端口 = {p}"),
            Err(e) => print_chain(&e),
        }
    }

    println!("\n== 2. Box<dyn Error + Send + Sync>：? 自动装箱，downcast_ref 取回 ==");
    for c in 0..=3 {
        match dynamic(c) {
            Ok(v) => println!("  case {c}: Ok({v})"),
            Err(e) => {
                let kind = if e.downcast_ref::<ParseIntError>().is_some() {
                    "ParseIntError"
                } else if let Some(ce) = e.downcast_ref::<ConfigError>() {
                    if matches!(ce, ConfigError::Missing(_)) {
                        "ConfigError::Missing"
                    } else {
                        "ConfigError"
                    }
                } else {
                    "其他（字符串错误等）"
                };
                println!("  case {c}: Err({e}) → 具体类型：{kind}");
            }
        }
    }
    let boxed: Box<dyn Error + Send + Sync> = "x".into();
    println!(
        "  Box<dyn Error + Send + Sync> 可以跨线程：{}",
        std::thread::spawn(move || boxed.to_string())
            .join()
            .unwrap()
    );
    println!(
        "  e.is::<ParseIntError>() = {}",
        "abc"
            .parse::<i32>()
            .map_err(|e| Box::new(e) as Box<dyn Error>)
            .unwrap_err()
            .is::<ParseIntError>()
    );

    println!("\n== 3. CString / CStr / extern \"C\" ==");
    let c = CString::new("hello 世界").unwrap(); // 末尾自动加 \0
    println!(
        "  as_bytes_with_nul 长度 = {}（比字符串多 1）",
        c.as_bytes_with_nul().len()
    );
    // SAFETY: c 是以 \0 结尾的有效 C 字符串，且存活期覆盖调用
    println!("  libc strlen = {}（字节数，不是字符数）", unsafe {
        strlen(c.as_ptr())
    });
    // SAFETY: abs 是纯函数
    println!("  libc abs(-7) = {}", unsafe { abs(-7) });
    println!(
        "  CString::new(\"a\\0b\") 失败？{}（内部不允许 \\0）",
        CString::new("a\0b").is_err()
    );
    let raw: &[u8] = b"raw\0"; // 用变量而不是字面量：字面量的话 clippy 会建议直接写 c"raw"
    let cs: &CStr = CStr::from_bytes_with_nul(raw).unwrap();
    println!(
        "  CStr → to_str = {:?}；to_string_lossy = {}；c\"literal\" = {:?}",
        cs.to_str(),
        cs.to_string_lossy(),
        c"字面量 C 字符串"
    );
    println!(
        "  CStr::from_bytes_until_nul = {:?}",
        CStr::from_bytes_until_nul(b"ab\0cd\0").unwrap()
    );
    println!(
        "  c_int 大小 = {}；c_char = {}",
        size_of::<c_int>(),
        size_of::<c_char>()
    );

    println!("\n== 4. panic：catch_unwind / set_hook / panic_any / resume_unwind ==");
    // 把 hook 换成「只记录位置和消息」的版本，避免默认信息混进输出
    static LOG: Mutex<Vec<String>> = Mutex::new(Vec::new());
    let old = panic::take_hook(); // 保存默认 hook，结束后还原
    panic::set_hook(Box::new(|info| {
        let loc = info.location().map(|l| l.line() > 0).unwrap_or(false);
        let msg = info.payload_as_str().unwrap_or("<非字符串载荷>"); // 1.91+ 稳定
        LOG.lock()
            .unwrap()
            .push(format!("hook 看到：{msg}（有位置信息：{loc}）"));
    }));

    let r = panic::catch_unwind(|| {
        let v: Vec<i32> = vec![];
        v[3] // 越界 panic
    });
    println!("  catch_unwind(越界) → Err? {}", r.is_err());
    let payload: Box<dyn Any + Send> = r.unwrap_err();
    // payload 的类型：panic!("字面量") 是 &'static str；panic!("{}", x) 是 String
    if let Some(s) = payload.downcast_ref::<String>() {
        println!("  载荷是 String：{s}");
    } else if let Some(s) = payload.downcast_ref::<&str>() {
        println!("  载荷是 &str：{s}");
    }
    let r = panic::catch_unwind(|| panic!("字面量消息"));
    println!(
        "  panic!(\"字面量\") 的载荷是 &str？{}",
        r.unwrap_err().is::<&str>()
    );
    let r = panic::catch_unwind(|| {
        let n = 7;
        panic!("带格式化 {n}")
    });
    println!(
        "  panic!(\"{{n}}\") 的载荷是 String？{}",
        r.unwrap_err().is::<String>()
    );
    let r = panic::catch_unwind(|| panic::panic_any(42i32)); // 任意 'static + Send 的载荷
    println!(
        "  panic_any(42) 载荷 downcast::<i32> = {:?}",
        r.unwrap_err().downcast::<i32>().ok()
    );
    // 捕获 &mut 需要 AssertUnwindSafe：你向编译器保证 panic 后不会观察到坏状态
    let mut counter = 0;
    let _ = panic::catch_unwind(AssertUnwindSafe(|| {
        counter += 1;
        panic!("改了一半");
    }));
    println!("  panic 之前的修改仍然可见：counter = {counter}");
    // resume_unwind：继续往上抛，不触发 hook
    let r = panic::catch_unwind(|| {
        let inner = panic::catch_unwind(|| -> i32 { panic!("内层") });
        if let Err(p) = inner {
            panic::resume_unwind(p); // 不再调用 hook
        }
    });
    println!("  resume_unwind 后外层仍是 Err：{}", r.is_err());
    // 线程里的 panic 只终结该线程
    let jr = std::thread::spawn(|| -> u8 { panic!("线程内 panic") }).join();
    println!("  线程 panic 后 join = Err：{}", jr.is_err());
    panic::set_hook(old); // 还原默认 hook
    for line in LOG.lock().unwrap().iter() {
        println!("  [LOG] {line}");
    }

    println!("\n== 5. #[track_caller] / Location ==");
    let here = Location::caller();
    let there = where_am_i(); // 报告的是这一行，不是 where_am_i 内部
    println!(
        "  main 里 Location::caller().line = {}；where_am_i() 报告的行 = {}（应比前者大 1）",
        here.line(),
        there.line()
    );
    println!(
        "  file 以 .rs 结尾：{}；column > 0：{}",
        there.file().ends_with(".rs"),
        there.column() > 0
    );

    println!("\n== 6. Option::unwrap/expect/Result 上 #[track_caller]：panic 信息指向调用点 ==");
    println!(
        "  （标准库的 unwrap/expect/索引都标了 #[track_caller]，所以报错行号是你的代码，不是 core 内部）"
    );

    println!("\n== 7. 自定义 Termination：main 的返回值决定退出码 ==");
    let o = Outcome(false);
    println!(
        "  Outcome(false).report() == ExitCode::from(3)？（ExitCode 不能直接比较，用 Debug 看）{:?}",
        o.report()
    );
    println!(
        "  本程序 main 返回 ExitCode::SUCCESS；若返回 Err(e)，退出码 1 并向 stderr 打印 Debug 形式"
    );
    ExitCode::SUCCESS
}
