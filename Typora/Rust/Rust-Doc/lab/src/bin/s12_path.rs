//! # s12_path：Path / PathBuf / OsStr 全家桶（纯字符串操作，不碰磁盘，除 canonicalize 一节）
//!
//! 运行：`cargo run -p lab --bin s12_path`
//! 观察：
//!   - `Path` 是不定长类型（像 `str`），`PathBuf` 是拥有版本（像 `String`）。
//!   - `join` 遇到绝对路径会**替换**整个路径（经典坑）。
//!   - `file_stem/extension` 对 `a.tar.gz`、`.bashrc` 的边界行为。
//!   - `components()` 不会解析 `..`；`canonicalize` 才会（并且要求路径真实存在）。
//!
//! 试着改改：
//! 1. 把 `p.to_str().unwrap()` 用在一个含非 UTF-8 字节的路径上（见第 7 节）：unwrap 会 panic，换成 `to_string_lossy` 就不会。
//! 2. 写 `let s: &str = Path::new("a");`：E0308 mismatched types（`Path` 不是 `str`）。
//! 3. 写 `let p: Path = Path::new("a");`：E0277 size cannot be known（Path 是 unsized，只能放在引用/Box 后面）。
//! 4. 把 `join("/etc")` 改成 `join("etc")`，对比结果。
//! 5. `Path::new("a/b").strip_prefix("x")`：返回 Err(StripPrefixError)，用 `?` 往上传时需要转换。

use std::ffi::{OsStr, OsString};
use std::path::{Component, Path, PathBuf};

// 故意演示 `join("/etc")` 会覆盖前缀；clippy::join_absolute_paths 正是针对这个坑的 lint，这里有意允许。
#[allow(clippy::join_absolute_paths)]
fn main() {
    println!("== 1. 构造：Path::new 借用，PathBuf 拥有 ==");
    let p: &Path = Path::new("/usr/local/lib/libfoo.tar.gz"); // 不分配：只是对 &str 的重新解释
    let mut buf: PathBuf = PathBuf::from("/usr");
    buf.push("local"); // push 追加一段（用平台分隔符）
    buf.push("lib");
    println!("buf = {}", buf.display()); // 显示用 display()，Path 没实现 Display
    println!(
        "buf.as_path() == Path::new(\"/usr/local/lib\")? {}",
        buf.as_path() == Path::new("/usr/local/lib")
    );

    println!("\n== 2. 拆解 ==");
    println!("parent    = {:?}", p.parent()); // Some("/usr/local/lib")
    println!("file_name = {:?}", p.file_name()); // Some("libfoo.tar.gz")  （OsStr）
    println!("file_stem = {:?}", p.file_stem()); // Some("libfoo.tar")  只去掉最后一个扩展名
    println!("extension = {:?}", p.extension()); // Some("gz")
    println!(
        "\".bashrc\" 的 extension = {:?}, stem = {:?}",
        Path::new(".bashrc").extension(),
        Path::new(".bashrc").file_stem()
    );
    println!(
        "\"foo.\" 的 extension = {:?}",
        Path::new("foo.").extension()
    ); // Some("")
    println!(
        "\"/\" 的 parent = {:?}, file_name = {:?}",
        Path::new("/").parent(),
        Path::new("/").file_name()
    );
    println!(
        "\"a/..\" 的 file_name = {:?}",
        Path::new("a/..").file_name()
    ); // None：以 .. 结尾
    println!(
        "is_absolute = {}, is_relative = {}, has_root = {}",
        p.is_absolute(),
        p.is_relative(),
        p.has_root()
    );

    println!("\n== 3. 拼接与修改 ==");
    println!(
        "join(\"x\")       = {}",
        Path::new("/a/b").join("x").display()
    );
    println!(
        "join(\"/etc\")    = {}  <- 绝对路径会替换整个前缀！",
        Path::new("/a/b").join("/etc").display()
    );
    println!(
        "with_extension  = {}",
        Path::new("report.txt").with_extension("md").display()
    );
    println!(
        "with_extension(\"\") = {}",
        Path::new("report.txt").with_extension("").display()
    );
    println!(
        "with_file_name  = {}",
        Path::new("/a/b.txt").with_file_name("c.txt").display()
    );
    let mut m = PathBuf::from("/a/b/c.txt");
    m.set_extension("rs");
    m.pop(); // 去掉最后一段
    m.push("d");
    m.set_file_name("e.rs");
    println!("set_extension/pop/push/set_file_name 后 = {}", m.display());

    println!("\n== 4. 前缀判断 ==");
    println!("starts_with(\"/usr\") = {}", p.starts_with("/usr"));
    println!(
        "starts_with(\"/us\")  = {}  <- 按「组件」比较，不是字符串前缀",
        p.starts_with("/us")
    );
    println!(
        "ends_with(\"tar.gz\") = {}  <- 同理按组件",
        p.ends_with("tar.gz")
    );
    println!(
        "ends_with(\"libfoo.tar.gz\") = {}",
        p.ends_with("libfoo.tar.gz")
    );
    println!(
        "strip_prefix(\"/usr/local\") = {:?}",
        p.strip_prefix("/usr/local")
    );
    println!(
        "strip_prefix(\"/opt\") 是 Err? {}",
        p.strip_prefix("/opt").is_err()
    );

    println!("\n== 5. components / ancestors / iter ==");
    for c in Path::new("/a/./b/../c.txt").components() {
        let kind = match c {
            Component::RootDir => "RootDir",
            Component::CurDir => "CurDir",
            Component::ParentDir => "ParentDir",
            Component::Normal(_) => "Normal",
            Component::Prefix(_) => "Prefix(仅 Windows)",
        };
        println!("  {:<20} {:?}", kind, c);
    }
    println!(
        "Path::new(\"a//b/./c\").components 去掉了重复分隔符与中间的 '.'：{:?}",
        Path::new("a//b/./c").components().collect::<PathBuf>()
    );
    let anc: Vec<_> = Path::new("/a/b/c")
        .ancestors()
        .map(|a| a.display().to_string())
        .collect();
    println!("ancestors = {:?}", anc);

    println!("\n== 6. 词法规整（手写）vs canonicalize（访问文件系统） ==");
    println!(
        "components 不解析 '..': {}",
        Path::new("/a/b/../c").display()
    );
    let cwd = std::env::current_dir().unwrap();
    // canonicalize：路径必须存在；解析符号链接与 ..；返回绝对路径
    let canon = cwd
        .join("..")
        .join(cwd.file_name().unwrap())
        .canonicalize()
        .unwrap();
    println!(
        "canonicalize(cwd/../<cwd名>) 回到了 cwd？{}",
        canon == cwd.canonicalize().unwrap()
    );
    println!(
        "canonicalize 不存在的路径 => {:?}",
        Path::new("/definitely/not/here")
            .canonicalize()
            .map_err(|e| e.kind())
    );
    // std::path::absolute：只补成绝对路径，不查磁盘，不解析符号链接（也不去掉 ..）
    let abs = std::path::absolute("some/rel/../x").unwrap();
    println!(
        "absolute 保留 '..'：以 \"some/rel/../x\" 结尾？{}",
        abs.ends_with("some/rel/../x")
    );
    println!(
        "exists = {}, try_exists = {:?}",
        Path::new("/").exists(),
        Path::new("/").try_exists()
    );

    println!("\n== 7. OsStr / OsString：不保证是 UTF-8 的字符串 ==");
    let os: &OsStr = OsStr::new("hello");
    println!("OsStr -> to_str = {:?}, len = {}", os.to_str(), os.len());
    let mut oss: OsString = OsString::from("dir");
    oss.push("/sub");
    println!("OsString = {:?}", oss);
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStrExt;
        // 0xFF 在 UTF-8 里非法，但 unix 文件名允许任意字节（除 '/' 和 '\0'）
        let weird = OsStr::from_bytes(b"bad\xFFname");
        println!("to_str = {:?}", weird.to_str()); // None
        println!("to_string_lossy = {}", weird.to_string_lossy()); // bad�name
        println!("as_bytes = {:?}", weird.as_bytes());
    }

    println!("\n== 8. 泛型 API 的惯用签名：impl AsRef<Path> ==");
    fn ext_of(p: impl AsRef<Path>) -> Option<String> {
        p.as_ref()
            .extension()
            .map(|e| e.to_string_lossy().into_owned())
    }
    println!(
        "{:?} {:?} {:?}",
        ext_of("a.rs"),
        ext_of(String::from("b.toml")),
        ext_of(PathBuf::from("c"))
    );
    println!(
        "分隔符常量 MAIN_SEPARATOR = {:?}, 'is_separator(\\\\)' = {}",
        std::path::MAIN_SEPARATOR,
        std::path::is_separator('\\')
    );
}
