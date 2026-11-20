//! # e08 · thiserror：给“库”设计错误类型
//!
//! 运行：`cargo run -p lab-ext --bin e08_thiserror_lib`
//!
//! 定位：库（library）要给调用方一个**具体的、可匹配的**错误 enum，这样别人才能 `match` 后分别处理；
//! 应用（binary）则更愿意用 `anyhow` 一口吞（见 `e07_anyhow_app`）。
//! thiserror 只是帮你生成 `Display` / `Error` / `From` 的样板代码，用完不留痕迹（不进入公开 API）。
//!
//! 本文件模拟一个叫 `mini_ini` 的小库（放在 `mod mini_ini` 里），最后再由“应用代码”调用它。
//!
//! 观察什么：
//! - `#[error("...")]` 生成 Display；字段可用 `{0}`、`{name}`、`{name:?}` 引用；
//! - `#[from]` 同时生成 `From<E>` 和 `source()`，`?` 就能自动转换；
//! - `#[source]` 只标注原因链，不生成 From（需要附加上下文时用）；
//! - `#[error(transparent)]` 把 Display 和 source 都转发给内部错误（用于“其他”兜底变体）；
//! - `#[non_exhaustive]`：以后新增变体不算破坏性变更，调用方 `match` 必须写 `_ =>`；
//! - 错误里携带结构化字段（行号、键名），调用方不必解析字符串。
//!
//! 试着改改：
//! 1. 把 `Error::BadInt` 上的 `#[from]` 改成 `#[source]`，观察 `get_int` 里的 `?` 报 E0277
//!    （`From<ParseIntError>` 没有了，`?` 无法转换）；
//! 2. 给 `Error` 加一个新变体 `Timeout`：第 5 步的 match 因为有兜底分支 `Err(other)` 照常编译。
//!    注意：`#[non_exhaustive]` 只对“其他 crate”生效；本演示库和应用在同一个 crate 里，
//!    所以即使去掉兜底分支也能编译。真实项目里它们是两个 crate，去掉兜底就会得到 E0004；
//! 3. 把某个 `#[error("...{line}")]` 里的 `{line}` 改成 `{lin}`，观察编译期报错（thiserror 在编译期检查字段名）；
//! 4. 在 `Io` 的 `#[error("无法读取文件 {path}")]` 末尾追加 `: {source}`，
//!    再对比第 4 步和第 7 步的输出：原因文字会在 Display 里重复出现（这是常见的“错误信息重复”坑）。

mod mini_ini {
    use std::collections::BTreeMap;
    use std::path::Path;
    use thiserror::Error;

    /// 库对外暴露的唯一错误类型。
    /// `non_exhaustive`：保留“以后加变体”的自由，不算 semver 破坏。
    #[derive(Debug, Error)]
    #[non_exhaustive]
    pub enum Error {
        /// 读文件失败：带路径，所以用 #[source]（只标注原因链，不生成 From）
        #[error("无法读取文件 {path}")]
        Io {
            path: String,
            #[source] // 只标注“原因”，不生成 From（因为我们还要带上 path）
            source: std::io::Error,
        },

        /// 带位置信息的语法错误
        #[error("第 {line} 行语法错误: {reason}")]
        Syntax { line: usize, reason: &'static str },

        /// 键重复：结构化字段让调用方能直接取用
        #[error("键 `{key}` 在第 {first} 行和第 {second} 行重复定义")]
        DuplicateKey {
            key: String,
            first: usize,
            second: usize,
        },

        /// 值的类型转换失败：用 #[from] 吞掉标准库的 ParseIntError
        #[error("值不是整数")]
        BadInt(#[from] std::num::ParseIntError),

        /// transparent：不加自己的描述，Display 与 source 全部转发给内部
        /// 常用于“其他错误”兜底，或对外屏蔽具体实现细节。
        #[error(transparent)]
        Other(#[from] Box<dyn std::error::Error + Send + Sync>),
    }

    /// 库自己的 Result 别名。错误类型作为带默认值的参数：
    /// 常见写法 `Result<T>` 很短，需要别的错误类型时还能写 `Result<T, OtherError>`。
    pub type Result<T, E = Error> = std::result::Result<T, E>;

    pub fn parse(text: &str) -> Result<BTreeMap<String, String>> {
        let mut map = BTreeMap::new();
        let mut first_seen: BTreeMap<String, usize> = BTreeMap::new();
        for (i, raw) in text.lines().enumerate() {
            let line_no = i + 1;
            let line = raw.trim();
            if line.is_empty() || line.starts_with(';') {
                continue;
            }
            let (k, v) = line.split_once('=').ok_or(Error::Syntax {
                line: line_no,
                reason: "缺少 '='",
            })?;
            let key = k.trim();
            if key.is_empty() {
                return Err(Error::Syntax {
                    line: line_no,
                    reason: "键为空",
                });
            }
            if let Some(&first) = first_seen.get(key) {
                return Err(Error::DuplicateKey {
                    key: key.into(),
                    first,
                    second: line_no,
                });
            }
            first_seen.insert(key.into(), line_no);
            map.insert(key.to_string(), v.trim().to_string());
        }
        Ok(map)
    }

    pub fn parse_file(path: &Path) -> Result<BTreeMap<String, String>> {
        let text = std::fs::read_to_string(path).map_err(|source| Error::Io {
            path: path.display().to_string(),
            source,
        })?;
        parse(&text)
    }

    /// 取整数值：`?` 借助 #[from] 把 ParseIntError 转成 Error::BadInt
    pub fn get_int(map: &BTreeMap<String, String>, key: &str) -> Result<Option<i64>> {
        match map.get(key) {
            None => Ok(None),
            Some(v) => Ok(Some(v.parse::<i64>()?)),
        }
    }

    /// 演示 transparent：把任意第三方错误装进来
    pub fn from_third_party(msg: &str) -> Result<()> {
        let boxed: Box<dyn std::error::Error + Send + Sync> = msg.into();
        Err(boxed.into())
    }
}

use std::error::Error as _; // 引入 trait 才能调用 .source()
use std::path::PathBuf;

fn step(title: &str) {
    println!("\n── {title} ──");
}

/// 打印一个错误及其整条 source 链（应用里常见的“报告”函数）
fn report(e: &dyn std::error::Error) {
    println!("  错误: {e}");
    let mut cur = e.source();
    let mut depth = 1;
    while let Some(c) = cur {
        println!("  {}└ 原因: {c}", "  ".repeat(depth));
        cur = c.source();
        depth += 1;
    }
}

fn main() {
    step("1. 正常解析");
    let map = mini_ini::parse("; 注释\nname = demo\nport = 8080\n").unwrap();
    println!("  {map:?}");
    println!("  port = {:?}", mini_ini::get_int(&map, "port").unwrap());

    step("2. 各种错误：Display 来自 #[error(...)]");
    for text in ["a=1\nb\n", "=3\n", "x=1\ny=2\nx=3\n"] {
        match mini_ini::parse(text) {
            Ok(_) => println!("  居然成功"),
            Err(e) => report(&e),
        }
    }

    step("3. #[from]：? 自动转换，source() 指向原始错误");
    let map = mini_ini::parse("port = abc\n").unwrap();
    match mini_ini::get_int(&map, "port") {
        Ok(_) => println!("  居然成功"),
        Err(e) => {
            report(&e);
            println!(
                "  source 是 ParseIntError 吗? {}",
                e.source()
                    .is_some_and(|s| s.is::<std::num::ParseIntError>())
            );
        }
    }

    step("4. #[source]：Io 变体带着路径，source 是 io::Error");
    let missing = PathBuf::from("/definitely/not/here.ini");
    let e = mini_ini::parse_file(&missing).unwrap_err();
    report(&e);

    step("5. 调用方按变体处理：这就是用 enum 而不是 String 的意义");
    let attempts = ["a=1\na=2\n", "oops\n", "k=1\n"];
    for text in attempts {
        match mini_ini::parse(text) {
            Ok(m) => println!("  OK {m:?}"),
            // 因为字段是结构化的，可以做精确处理，比如 IDE 跳转到第 first 行
            Err(mini_ini::Error::DuplicateKey { key, first, second }) => {
                println!("  重复键 {key}: 请合并第 {first} 与 {second} 行")
            }
            Err(mini_ini::Error::Syntax { line, .. }) => println!("  语法错误，高亮第 {line} 行"),
            // non_exhaustive：库未来增加变体时，这里必须有兜底分支，调用方代码不会被打破
            Err(other) => println!("  其他错误: {other}"),
        }
    }

    step("6. transparent：兜底变体，Display 与 source 原样转发");
    let e = mini_ini::from_third_party("来自第三方的错误信息").unwrap_err();
    report(&e);
    println!("  Debug 形式: {e:?}");

    step("7. 与 anyhow 衔接：库返回 thiserror 类型，应用用 anyhow 汇总");
    let r: anyhow::Result<()> = (|| {
        mini_ini::parse_file(&missing)?; // mini_ini::Error 实现了 std::error::Error + Send + Sync + 'static
        Ok(())
    })();
    println!("  {:#}", r.unwrap_err());
}
