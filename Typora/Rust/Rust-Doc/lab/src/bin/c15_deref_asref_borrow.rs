//! # c15_deref_asref_borrow：`Deref`、`AsRef`、`Borrow`、`From`/`Into` 到底谁是谁
//!
//! 运行：`cargo run -p lab --bin c15_deref_asref_borrow`
//!
//! ## 观察什么
//! - `Deref`：「我就是个指针」，隐式发生（deref 强制转换），一个类型只有一个 Target。
//! - `AsRef<T>`：「我能便宜地借出一个 &T」，显式调用，一个类型可以实现多个 `AsRef<X>`；
//!   写 API 时用 `impl AsRef<str>` / `impl AsRef<Path>` 让调用者随便传 `&str`、`String`、`PathBuf`……
//! - `Borrow<T>`：和 AsRef 签名相同，但多一个契约：借出来的值与原值的 `Eq`/`Ord`/`Hash` 必须一致；
//!   `HashMap<String, V>::get(&str)` 就靠它。
//! - 自定义一个「不区分大小写的 key」，看看违反 Borrow 契约会怎样（查不到）。
//! - `ToOwned` 是 `Borrow` 的反方向：`&str → String`、`&[T] → Vec<T>`。
//!
//! ## 试着改改
//! 1. 把 `greet(name: impl AsRef<str>)` 改成 `greet(name: &str)`，再传一个 `String`（不带 `&`）→ E0308。
//! 2. 把 `CaseInsensitive` 的 `impl Borrow<str>` 整段删掉，步骤 5 里 `m.get("Hello")` 立刻编译失败（E0308：expected `&CaseInsensitive`, found `&str`）。
//! 3. 在 `Meters` 上再实现 `AsRef<i64>`，调用 `m.as_ref()` 时会报 E0283（type annotations needed），要写 `AsRef::<f64>::as_ref(&m)`。
//! 4. 在步骤 3 里把 `HashMap<String, i32>` 换成 `HashMap<&str, i32>`，`get` 的参数怎么变？

use std::borrow::Borrow;
use std::collections::HashMap;
use std::ffi::OsStr;
use std::hash::{Hash, Hasher};
use std::ops::Deref;
use std::path::{Path, PathBuf};

fn step(n: u32, title: &str) {
    println!("\n── [{n}] {title} ──");
}

/// 接受任何「能看成 &str」的东西。
fn greet(name: impl AsRef<str>) -> String {
    format!("你好，{}！", name.as_ref())
}

/// 接受任何「能看成 &Path」的东西：&str / String / &Path / PathBuf / OsString 都行。
fn file_ext(p: impl AsRef<Path>) -> Option<String> {
    p.as_ref()
        .extension()
        .and_then(OsStr::to_str)
        .map(str::to_owned)
}

/// 泛型版本：同样的东西，写成 where 子句
fn total_len<S>(items: &[S]) -> usize
where
    S: AsRef<str>,
{
    items.iter().map(|s| s.as_ref().len()).sum()
}

/// 一个带单位的新类型：既是 f64 的包装，也能「看成」f64 / 字符串。
struct Meters(f64);

impl AsRef<f64> for Meters {
    fn as_ref(&self) -> &f64 {
        &self.0
    }
}
// 我们并不想让 Meters 隐式变成 f64（单位混淆会出 bug），所以不实现 Deref，只提供显式的 AsRef。

/// 一个真正的智能指针：Deref 到内部 str，同时实现 AsRef<str>，两者并存很常见。
struct Name(String);
impl Deref for Name {
    type Target = str;
    fn deref(&self) -> &str {
        &self.0
    }
}
impl AsRef<str> for Name {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

/// 不区分大小写的 key。要让它能在 HashMap 里被 &str 查，就得谨慎处理 Hash / Eq。
#[derive(Debug, Eq)]
struct CaseInsensitive(String);

impl PartialEq for CaseInsensitive {
    fn eq(&self, other: &Self) -> bool {
        self.0.eq_ignore_ascii_case(&other.0)
    }
}
impl Hash for CaseInsensitive {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.to_ascii_lowercase().hash(state); // 先转小写再哈希，保证与 Eq 自洽
    }
}

/// 反面教材：它的 Eq/Hash 是「忽略大小写」的，却借出普通 &str（str 的 Eq/Hash 区分大小写）。
/// 编译器不会拦你，错误只在运行时表现为「查不到」。
impl Borrow<str> for CaseInsensitive {
    fn borrow(&self) -> &str {
        &self.0
    }
}

fn main() {
    step(1, "impl AsRef<str>：一个函数，多种入参");
    let owned = String::from("小明");
    let literal = "小红";
    let boxed: Box<str> = "小刚".into();
    println!("    {}", greet(&owned)); // &String：&String 也实现了 AsRef<str>
    println!("    {}", greet(owned.clone())); // String
    println!("    {}", greet(literal)); // &str
    println!("    {}", greet(boxed)); // Box<str>
    println!("    {}", greet(Name("自定义类型".into())));

    step(2, "impl AsRef<Path>：文件路径 API 的标准写法");
    println!(
        "    file_ext(\"a/b/c.txt\")           = {:?}",
        file_ext("a/b/c.txt")
    );
    println!(
        "    file_ext(String)                = {:?}",
        file_ext(String::from("x.tar.gz"))
    );
    println!(
        "    file_ext(PathBuf)               = {:?}",
        file_ext(PathBuf::from("/tmp/photo.jpeg"))
    );
    println!(
        "    file_ext(Path::new(\"Makefile\")) = {:?}",
        file_ext(Path::new("Makefile"))
    );
    println!(
        "    total_len(&[\"ab\", \"cde\"])       = {}",
        total_len(&["ab", "cde"])
    );
    println!(
        "    total_len(&[String; 2])         = {}",
        total_len(&[String::from("xyz"), String::from("w")])
    );

    step(3, "Borrow：HashMap<String, V> 用 &str 查找");
    let mut stock: HashMap<String, i32> = HashMap::new();
    stock.insert("apple".to_string(), 5);
    stock.insert("pear".to_string(), 2);
    // get 的签名：fn get<Q>(&self, k: &Q) where K: Borrow<Q>, Q: Hash + Eq + ?Sized
    println!(
        "    stock.get(\"apple\") = {:?}（用 &str 查 String 的 key，不需要分配新 String）",
        stock.get("apple")
    );
    println!(
        "    stock.get(&String::from(\"pear\")) = {:?}",
        stock.get(&String::from("pear"))
    );
    // 因为 String: Borrow<str>，而且 String 与 str 的 Hash / Eq 行为完全一致。
    // 如果 Vec<u8> 当 key，可以用 &[u8] 查，原因同上。
    let key: &String = &String::from("x");
    let as_borrow: &str = key.borrow();
    println!("    手动：String.borrow() → &str = {as_borrow:?}");

    step(4, "AsRef 与 Deref 对比：隐式 vs 显式");
    let name = Name("Ferris".into());
    println!("    Deref 让 name.len() 可以直接调用：{}", name.len());
    println!(
        "    Deref 强制转换：fn takes(&str) 传 &name 直接过：{}",
        takes_str(&name)
    );
    println!("    AsRef 需要显式 .as_ref()：{}", name.as_ref());
    let m = Meters(3.5);
    let f: &f64 = m.as_ref();
    println!("    Meters.as_ref() = {f}（没有 Deref，所以 m + 1.0 之类会报错，类型安全）");

    step(5, "违反 Borrow 契约：Hash / Eq 必须与被借出的类型一致");
    let mut m: HashMap<CaseInsensitive, i32> = HashMap::new();
    m.insert(CaseInsensitive("Hello".into()), 1);
    println!(
        "    用 CaseInsensitive(\"HELLO\") 查：{:?}（自洽，查得到）",
        m.get(&CaseInsensitive("HELLO".into()))
    );
    // 下面 get::<str> 是因为我们（错误地）实现了 Borrow<str>：它借出 "Hello"，
    // 但 "Hello" 的 str 哈希 / 相等性与 CaseInsensitive 的完全不同，契约被破坏。
    println!(
        "    用 \"Hello\" 查：{:?}（哈希按小写算，与 str 的哈希对不上）",
        m.get("Hello")
    );
    println!(
        "    用 \"hello\" 查：{:?}（哈希碰巧对上了，但 str 相等性区分大小写，比较失败）",
        m.get("hello")
    );
    println!(
        "    结论：同一个 key，换个借出形式就查不到。标准库要求 x.borrow() 与 x 的 Eq/Ord/Hash 行为一致。"
    );

    step(6, "ToOwned：Borrow 的反方向");
    let s: &str = "slice";
    let owned: String = s.to_owned();
    let sl: &[i32] = &[1, 2, 3];
    let v: Vec<i32> = sl.to_owned();
    println!("    &str.to_owned() = {owned:?}，&[i32].to_owned() = {v:?}");
    println!("    Cow<str> 就是建立在 Borrow + ToOwned 之上的，见 c15_pin_cow_brief");

    step(7, "怎么选");
    println!("    - 我是个指针/包装，想被当成 T 用            → Deref");
    println!("    - 写 API，想让调用者传多种「像 str 的东西」 → 参数 impl AsRef<str>");
    println!("    - 实现容器的 get/contains 想接受借来的形式   → K: Borrow<Q>");
    println!("    - 要构造新值（消耗所有权）                  → From / Into");

    println!("\n全部完成");
}

fn takes_str(s: &str) -> usize {
    s.len()
}
