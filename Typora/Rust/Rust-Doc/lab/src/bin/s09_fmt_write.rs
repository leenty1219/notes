//! s09 写入目标与 Formatter 构造器: fmt::Write vs io::Write, debug_struct 系列, fmt::from_fn, 格式化宏
//!
//! 运行: `cargo run -p lab --bin s09_fmt_write`
//!
//! 观察输出:
//! - `write!`/`writeln!` 同一个宏, 能写进 `String`(靠 `fmt::Write`)也能写进 `Vec<u8>`/stdout(靠 `io::Write`),
//!   区别在返回值类型: `fmt::Result` 还是 `io::Result<()>`;
//! - `debug_struct`/`debug_tuple`/`debug_list`/`debug_set`/`debug_map` 手写 Debug, 并且 `{:#?}` 自动变成多行;
//! - `fmt::from_fn` 不定义新类型就造一个"可格式化的值"; `format_args!` 不分配内存;
//! - 返回 `Err(fmt::Error)` 的 Display 会怎样。
//!
//! 试着改改:
//! 1. 删掉 `Write as _`(即 `use std::fmt::{self, Write as _};` 改成 `use std::fmt;`), 编译器报 `E0599`:
//!    cannot write into `String`, 并提示 "trait `Write` which provides `write_fmt` is implemented but not in scope"。
//! 2. 把 `bytes.write_all(b"raw bytes\n").unwrap();` 的 `.unwrap()` 删掉, 得到 `unused_must_use` 警告
//!    (io::Result 必须处理; `write!` 到 String 同理)。
//! 3. 把 `Pair` 的 Debug 里的 `.finish()` 去掉(改成先 `let mut t = f.debug_tuple("Pair"); t.field(..);` 再 `Ok(())`),
//!    `{:?}` 会输出残缺的 `Pair(1, "x"`: 构造器只有 `finish()` 才会写出收尾的括号, 且编译器不报错。
//! 4. 在 `main` 里加一行 `println!("{}", Bad);`: 运行时 panic,
//!    `a formatting trait implementation returned an error when the underlying stream did not`
//!    (对 `format!`/`to_string` 则是 "a Display implementation returned an error unexpectedly")。

use std::fmt::{self, Write as _}; // 引入 trait 方法 write_str/write_fmt/write_char; `as _` 避免与 io::Write 重名
use std::io::{self, Write as _};

struct Inner {
    id: u32,
    tags: Vec<&'static str>,
}

impl fmt::Debug for Inner {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Inner")
            .field("id", &self.id)
            .field("tags", &self.tags)
            .finish_non_exhaustive() // 末尾加 ", .." 表示"还有字段没展示"
    }
}

struct Pair(i32, &'static str);

impl fmt::Debug for Pair {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("Pair").field(&self.0).field(&self.1).finish()
    }
}

struct Bag(Vec<i32>);

impl fmt::Debug for Bag {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // debug_list 适合"像数组"的类型; debug_set 适合"像集合"的类型(花括号)
        f.debug_list().entries(self.0.iter()).finish()
    }
}

struct SetLike(Vec<i32>);

impl fmt::Debug for SetLike {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_set().entries(self.0.iter()).finish()
    }
}

struct MapLike(Vec<(&'static str, i32)>);

impl fmt::Debug for MapLike {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_map()
            .entries(self.0.iter().map(|(k, v)| (k, v)))
            .finish()
    }
}

/// 永远失败的 Display: 模拟"底层写入出错"。
struct Bad;

impl fmt::Display for Bad {
    fn fmt(&self, _f: &mut fmt::Formatter<'_>) -> fmt::Result {
        Err(fmt::Error)
    }
}

/// 透明包装(newtype)的最佳实践: 直接委托给内部类型, 宽度/精度/符号全都继续生效。
struct Meters(f64);

impl fmt::Display for Meters {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.0, f)?; // 先交给 f64 处理 {:8.2} 等
        f.write_str(" m") // 单位后缀不参与对齐
    }
}

/// 表格: 先扫描一遍求列宽, 再用 `{:<w$}` / `{:>w$}` 输出。
struct Table {
    rows: Vec<(String, f64)>,
}

impl fmt::Display for Table {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let w = self
            .rows
            .iter()
            .map(|(n, _)| n.chars().count())
            .max()
            .unwrap_or(0);
        writeln!(f, "{:<w$} | {:>8}", "name", "price")?;
        writeln!(f, "{:-<w$}-+-{:->8}", "", "")?;
        for (name, price) in &self.rows {
            writeln!(f, "{name:<w$} | {price:>8.2}")?;
        }
        Ok(())
    }
}

fn main() {
    println!("== 1. fmt::Write: 往 String 里 write! ==");
    let mut buf = String::new();
    write!(buf, "{}-{}", 1, 2).unwrap(); // 返回 fmt::Result, 对 String 永不失败, 常 unwrap
    writeln!(buf, " (行尾)").unwrap();
    buf.write_str("write_str ").unwrap();
    buf.write_char('✓').unwrap();
    println!("{buf:?}");
    // 对比: format! 每次都新建 String; write! 复用已有缓冲, 循环里更省分配
    let mut line = String::new();
    for i in 0..3 {
        line.clear();
        write!(line, "item{i}").unwrap();
        print!("{line} ");
    }
    println!();

    println!("\n== 2. io::Write: 写进 Vec<u8> 和 stdout ==");
    let mut bytes: Vec<u8> = Vec::new();
    write!(bytes, "{:>4}|", 7).unwrap(); // 返回 io::Result<()>
    writeln!(bytes, "{:<4}|", 8).unwrap();
    bytes.write_all(b"raw bytes\n").unwrap();
    print!("{}", String::from_utf8_lossy(&bytes));
    let stdout = io::stdout();
    let mut out = stdout.lock(); // 大量输出时先 lock 一次, 避免每次 println! 都加锁
    writeln!(out, "写到加锁的 stdout").unwrap();
    out.flush().unwrap();
    drop(out);

    println!("\n== 3. Formatter 构造器: 手写 Debug ==");
    let inner = Inner {
        id: 7,
        tags: vec!["a", "b"],
    };
    println!("{inner:?}");
    println!("{inner:#?}");
    println!("{:?} | {:#?}", Pair(1, "x"), Pair(1, "x"));
    println!("{:?} {:?}", Bag(vec![1, 2, 3]), SetLike(vec![1, 2, 3]));
    println!("{:?}", MapLike(vec![("a", 1), ("b", 2)]));
    println!("{:#?}", MapLike(vec![("a", 1)]));

    println!("\n== 4. fmt::from_fn / format_args! / Arguments ==");
    let dotted = fmt::from_fn(|f| {
        for (i, part) in ["192", "168", "0", "1"].iter().enumerate() {
            if i > 0 {
                f.write_char('.')?;
            }
            f.write_str(part)?;
        }
        Ok(())
    });
    println!("from_fn: {dotted}");
    let s = fmt::format(format_args!("{}+{}", 1, 2)); // format! 宏就是它的包装
    println!("fmt::format: {s}");
    let args = format_args!("字面量无参数");
    println!("Arguments::as_str: {:?}", args.as_str()); // 无参数时可零成本拿到 &'static str
    let args2 = format_args!("x={}", 5);
    println!("有参数时 as_str: {:?}", args2.as_str());

    println!("\n== 5. 返回 Err(fmt::Error) 会怎样 ==");
    let mut sink = String::new();
    let r = write!(sink, "{}", Bad);
    println!(
        "write! 的结果: {r:?}; fmt::Error 的 Display: {}",
        fmt::Error
    );

    println!("\n== 6. 透明包装与表格 ==");
    println!(
        "|{}| |{:8.2}| |{:<8.1}| |{:+}|",
        Meters(3.0),
        Meters(2.5),
        Meters(9.0),
        Meters(1.0)
    );
    let t = Table {
        rows: vec![
            ("苹果".to_string(), 3.5),
            ("watermelon".to_string(), 12.25),
            ("kiwi".to_string(), 0.8),
        ],
    };
    print!("{t}");
    let rendered = t.to_string(); // 任何 Display 自动获得 to_string()
    println!(
        "(共 {} 行, {} 字节)",
        rendered.lines().count(),
        rendered.len()
    );

    println!("\n== 7. 编译期的字符串宏 ==");
    println!("concat!:     {}", concat!("a", 1, 2.5, true, 'c')); // 字面量拼接, 编译期完成
    println!("stringify!:  {}", stringify!(a + b * 2)); // 把 token 原样变字符串
    println!("line!/column!: {} / {}", line!(), column!());
    println!("module_path!: {}", module_path!());
    println!("env!:        {}", env!("CARGO_PKG_NAME")); // 编译期读环境变量, 缺失则编译失败
    println!("option_env!: {:?}", option_env!("SURELY_NOT_SET_12345"));
    let width = 6;
    println!(
        "format!(\"{{:>width$}}\") -> {:?}",
        format!("{:>width$}", "ab")
    );
    eprintln!("(这一行走 stderr, 管道重定向 1>/dev/null 时仍可见)");
}
