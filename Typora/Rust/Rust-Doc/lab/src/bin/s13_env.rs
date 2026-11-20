//! # s13_env：命令行参数、环境变量、当前目录、平台常量
//!
//! 运行：`cargo run -p lab --bin s13_env`
//! 带参数：`cargo run -p lab --bin s13_env -- --name 世界 -v extra1 extra2`
//! 观察：
//!   - `env::args()` 第 0 项是程序路径（因机器而异，不打印）；其余才是用户参数。
//!   - `env::var` 返回 `Result<String, VarError>`，区分「没设置」与「不是合法 UTF-8」。
//!   - 2024 edition 里 `env::set_var/remove_var` 是 `unsafe fn`（多线程下与 C 的 getenv 竞争是未定义行为）。
//!   - 手写一个极小的参数解析器（真实项目用 `clap`）。
//!
//! 试着改改：
//! 1. 删掉 `unsafe { ... }` 外壳直接调用 `env::set_var(..)`：2024 edition 报 E0133 call to unsafe function。
//! 2. 把 `Cargo.toml` 的 edition 改成 2021 再试（只能在你自己的副本里试，不要改本仓库）：直接编译通过（`deprecated_safe_2024` lint 默认 allow，不报警）。
//! 3. 运行 `RL_DEMO=hello cargo run -p lab --bin s13_env`，观察第 2 节输出的变化。
//! 4. 运行时传一个非 UTF-8 参数（shell 里用 `$'\xff'`），`env::args()` 会 panic，`args_os()` 不会。

use std::env;
use std::ffi::OsString;

#[derive(Debug, Default)]
struct Cli {
    name: Option<String>,
    verbose: bool,
    rest: Vec<String>,
}

fn parse(args: impl IntoIterator<Item = String>) -> Result<Cli, String> {
    let mut cli = Cli::default();
    let mut it = args.into_iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--name" | "-n" => cli.name = Some(it.next().ok_or("--name 需要一个值")?),
            "-v" | "--verbose" => cli.verbose = true,
            "--" => {
                cli.rest.extend(it.by_ref());
            }
            s if s.starts_with('-') => return Err(format!("未知选项 {s}")),
            _ => cli.rest.push(a),
        }
    }
    Ok(cli)
}

fn main() {
    println!("== 1. 命令行参数 ==");
    // skip(1) 跳过程序名；args() 在遇到非 UTF-8 参数时会 panic，args_os() 不会
    let user_args: Vec<String> = env::args().skip(1).collect();
    println!("用户参数个数 = {}", user_args.len());
    println!("用户参数 = {:?}", user_args);
    println!(
        "args_os 同样的内容 = {:?}",
        env::args_os().skip(1).collect::<Vec<OsString>>()
    );
    println!("解析结果 = {:?}", parse(user_args));
    println!(
        "解析测试：{:?}",
        parse(["-n", "Ann", "-v", "file"].map(String::from))
    );
    println!("解析测试：{:?}", parse(["--oops".to_string()]));
    println!("解析测试：{:?}", parse(["--name".to_string()]));

    println!("\n== 2. 读环境变量 ==");
    println!("RL_DEMO = {:?}", env::var("RL_DEMO")); // 默认 Err(NotPresent)
    println!("var_os  = {:?}", env::var_os("RL_DEMO"));
    // 常用写法：给默认值
    let who = env::var("RL_DEMO").unwrap_or_else(|_| "（未设置，用默认）".to_string());
    println!("who = {who}");
    // 区分 NotPresent 与 NotUnicode
    match env::var("RL_SURELY_NOT_SET_12345") {
        Ok(v) => println!("有值 {v}"),
        Err(env::VarError::NotPresent) => println!("NotPresent：没设置"),
        Err(env::VarError::NotUnicode(raw)) => println!("NotUnicode：{raw:?}"),
    }
    // 编译期环境变量：env!（缺失则编译失败）/ option_env!（缺失得 None）
    println!("env!(\"CARGO_PKG_NAME\") = {}", env!("CARGO_PKG_NAME"));
    println!(
        "option_env!(\"RL_NOT_AT_BUILD\") = {:?}",
        option_env!("RL_NOT_AT_BUILD")
    );

    println!("\n== 3. 写环境变量（2024 edition：unsafe） ==");
    // SAFETY: 本程序此刻只有主线程，没有别的线程在读写环境变量。
    unsafe {
        env::set_var("RL_S13_TMP", "42");
    }
    println!("设置后 var = {:?}", env::var("RL_S13_TMP"));
    let n: i32 = env::var("RL_S13_TMP")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);
    println!("解析为数字 = {n}");
    // SAFETY: 同上。
    unsafe {
        env::remove_var("RL_S13_TMP");
    }
    println!("remove 后 var = {:?}", env::var("RL_S13_TMP"));

    println!("\n== 4. vars()：遍历全部（排序后只打印我们关心的几个） ==");
    let mut keys: Vec<String> = env::vars()
        .map(|(k, _)| k)
        .filter(|k| k == "PATH" || k == "HOME")
        .collect();
    keys.sort();
    println!("PATH/HOME 是否存在 = {:?}", keys);
    // PATH 的拆分：split_paths / join_paths（跨平台分隔符 ':' 或 ';'）
    if let Some(path) = env::var_os("PATH") {
        let n = env::split_paths(&path).count();
        println!(
            "PATH 有 {} 段（>0 即可）: {}",
            if n > 0 { "若干" } else { "0" },
            n > 0
        );
    }
    let joined = env::join_paths(["/a", "/b"]).unwrap();
    println!("join_paths([\"/a\",\"/b\"]) = {:?}", joined);

    println!("\n== 5. 目录与平台常量 ==");
    let cwd = env::current_dir().unwrap();
    println!("current_dir 是绝对路径？{}", cwd.is_absolute());
    println!("temp_dir 是绝对路径？{}", env::temp_dir().is_absolute());
    let exe = env::current_exe().unwrap();
    println!("current_exe 的文件名 = {:?}", exe.file_name().unwrap());
    println!(
        "OS = {}, ARCH = {}, FAMILY = {}",
        env::consts::OS,
        env::consts::ARCH,
        env::consts::FAMILY
    );
    println!(
        "EXE_SUFFIX = {:?}, DLL_EXTENSION = {:?}",
        env::consts::EXE_SUFFIX,
        env::consts::DLL_EXTENSION
    );
    println!(
        "cfg!(target_os = \"macos\") = {}",
        cfg!(target_os = "macos")
    );
    // home_dir 曾被弃用（Windows 行为怪），1.85 起行为已修正并取消弃用；跨平台项目常用 `dirs` crate
    println!("home_dir 有值？{}", env::home_dir().is_some());
    // 改变进程工作目录是全进程状态，多线程下慎用
    env::set_current_dir(env::temp_dir()).unwrap();
    println!(
        "set_current_dir 后 == temp_dir().canonicalize()? {}",
        env::current_dir().unwrap() == env::temp_dir().canonicalize().unwrap()
    );
}
