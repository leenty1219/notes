//! # s19_hash_any：Hash/Hasher、Eq 一致性、Any/TypeId/downcast、type_name、Borrow/Cow、convert
//!
//! 运行：`cargo run -p lab --bin s19_hash_any`
//! 观察：
//!   - `DefaultHasher::new()` 在**同一版本标准库内**输出稳定；`RandomState` 每个实例种子不同（HashMap 防 DoS）。
//!   - 手写 `Hash` 必须与 `Eq` 一致：`a == b` ⇒ `hash(a) == hash(b)`（本例大小写不敏感的键）。
//!   - `Box<dyn Any>` 的 `downcast`；`TypeId` 比较；`type_name` 仅作调试用，不保证稳定。
//!   - `Borrow` 让 `HashMap<String, _>` 能用 `&str` 查；`Cow` 避免不必要的分配。
//!   - `From/Into/TryFrom/AsRef/FromStr` 的惯用实现。
//!
//! 试着改改：
//! 1. 把 `CaseInsensitive` 的 `Hash` 改成直接 `self.0.hash(h)`（不转小写）：Eq 说相等、hash 不同 →
//!    HashMap 查找可能失败（逻辑错误，不会 panic 也不会编译报错）。运行第 3 节观察。
//! 2. 对 `f64` 作 HashMap 的 key（`m.insert(1.5f64, 1)`）：编译报错，`f64` 没有 `Hash`/`Eq`（NaN != NaN）。
//! 3. 把 `downcast::<i32>()` 改成 `downcast::<i64>()`：返回 Err(原 Box)，不是 panic。
//! 4. 给 `Wrapper` 删除 `impl From<u8> for Wrapper` 后 `let w: Wrapper = 3u8.into();`：E0277。
//! 5. 把 `Cow::Borrowed` 分支里的 `.to_mut()` 调用观察：此时才发生克隆（写时复制）。

use std::any::{Any, TypeId, type_name, type_name_of_val};
use std::borrow::{Borrow, Cow};
use std::collections::hash_map::{DefaultHasher, RandomState};
use std::collections::{HashMap, HashSet};
use std::convert::{Infallible, TryFrom};
use std::hash::{BuildHasher, Hash, Hasher};
use std::str::FromStr;

// ---- 3. 自定义 Hash：大小写不敏感的键 ----
#[derive(Debug, Clone)]
struct CaseInsensitive(String);
impl PartialEq for CaseInsensitive {
    fn eq(&self, o: &Self) -> bool {
        self.0.eq_ignore_ascii_case(&o.0)
    }
}
impl Eq for CaseInsensitive {}
impl Hash for CaseInsensitive {
    fn hash<H: Hasher>(&self, h: &mut H) {
        // 必须与 eq 保持一致：忽略大小写 → 先转小写再喂给 hasher
        for b in self.0.bytes() {
            h.write_u8(b.to_ascii_lowercase());
        }
    }
}

fn hash_of<T: Hash>(t: &T) -> u64 {
    let mut h = DefaultHasher::new();
    t.hash(&mut h);
    h.finish()
}

// ---- 7. convert ----
#[derive(Debug, PartialEq)]
struct Wrapper(u8);
impl From<u8> for Wrapper {
    fn from(v: u8) -> Self {
        Wrapper(v)
    }
}
#[derive(Debug)]
#[allow(dead_code)] // 字段只通过 Debug 输出被「使用」，dead_code 分析会忽略 derive(Debug)
struct Even(u32);
impl TryFrom<u32> for Even {
    type Error = String;
    fn try_from(v: u32) -> Result<Self, String> {
        if v.is_multiple_of(2) {
            Ok(Even(v))
        } else {
            Err(format!("{v} 不是偶数"))
        }
    }
}
#[derive(Debug)]
#[allow(dead_code)] // 同上
struct Rgb(u8, u8, u8);
impl FromStr for Rgb {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, String> {
        let s = s.strip_prefix('#').ok_or("缺少 #")?;
        if s.len() != 6 {
            return Err("需要 6 位十六进制".into());
        }
        let p = |i: usize| u8::from_str_radix(&s[i..i + 2], 16).map_err(|e| e.to_string());
        Ok(Rgb(p(0)?, p(2)?, p(4)?))
    }
}

fn print_len(s: impl AsRef<str>) -> usize {
    s.as_ref().len()
}

fn normalize(s: &str) -> Cow<'_, str> {
    if s.contains(' ') {
        Cow::Owned(s.replace(' ', "_"))
    } else {
        Cow::Borrowed(s)
    }
}

// 第 7 节展示 std::convert::identity，故意写 filter_map(identity)；clippy 更推荐 flatten()。
#[allow(clippy::filter_map_identity)]
fn main() {
    println!("== 1. Hasher：DefaultHasher 同一进程内同输入同输出 ==");
    println!(
        "hash_of(\"abc\") 两次相等？{}",
        hash_of(&"abc") == hash_of(&"abc")
    );
    println!(
        "hash_of(\"abc\") 与 String::from(\"abc\") 相等？{}（str 与 String 保证同哈希，所以 HashMap<String,_> 能用 &str 查）",
        hash_of(&"abc") == hash_of(&String::from("abc"))
    );
    println!(
        "hash_of((1,2)) != hash_of((2,1))？{}",
        hash_of(&(1, 2)) != hash_of(&(2, 1))
    );
    let mut h = DefaultHasher::new();
    h.write_u32(7);
    h.write(b"xyz"); // 逐段喂数据
    println!("手动 write 后 finish 是 u64：{}", h.finish() != 0);
    println!(
        "DefaultHasher::new() 无种子：不同进程/同一程序再次运行也相同（但标准库版本可能改变，别持久化）"
    );

    println!("\n== 2. BuildHasher / RandomState：HashMap 的哈希器工厂 ==");
    let s1 = RandomState::new();
    let s2 = RandomState::new();
    println!(
        "同一个 RandomState 对同值哈希相同：{}",
        s1.hash_one("k") == s1.hash_one("k")
    ); // 1.71+ hash_one
    println!(
        "两个 RandomState 的哈希通常不同（防止哈希洪水攻击）：{}",
        s1.hash_one("k") != s2.hash_one("k")
    );

    println!("\n== 3. 自定义 Hash 与 Eq 一致 ==");
    let a = CaseInsensitive("Hello".into());
    let b = CaseInsensitive("hELLO".into());
    println!(
        "a == b ? {}；hash 相同？{}",
        a == b,
        hash_of(&a) == hash_of(&b)
    );
    let mut set = HashSet::new();
    set.insert(a.clone());
    println!("插入 b 返回 {}（false = 已存在）", set.insert(b.clone()));
    let mut m: HashMap<CaseInsensitive, i32> = HashMap::new();
    m.insert(a, 1);
    *m.entry(b).or_insert(0) += 10;
    println!(
        "映射条目数 = {}，值 = {:?}",
        m.len(),
        m.values().collect::<Vec<_>>()
    );

    println!("\n== 4. Any / TypeId / downcast ==");
    println!(
        "TypeId::of::<i32>() == TypeId::of::<i32>()：{}；与 u32：{}",
        TypeId::of::<i32>() == TypeId::of::<i32>(),
        TypeId::of::<i32>() == TypeId::of::<u32>()
    );
    let items: Vec<Box<dyn Any>> = vec![
        Box::new(42i32),
        Box::new("str 字面量"),
        Box::new(String::from("owned")),
        Box::new(3.5f64),
    ];
    for (i, it) in items.iter().enumerate() {
        if let Some(n) = it.downcast_ref::<i32>() {
            println!("  [{i}] i32 = {n}");
        } else if let Some(s) = it.downcast_ref::<&str>() {
            println!("  [{i}] &str = {s}");
        } else if let Some(s) = it.downcast_ref::<String>() {
            println!("  [{i}] String = {s}");
        } else {
            println!("  [{i}] 未知类型，is::<f64>() = {}", it.is::<f64>());
        }
    }
    let boxed: Box<dyn Any> = Box::new(7i32);
    match boxed.downcast::<i64>() {
        Ok(v) => println!("意外 i64 = {v}"),
        Err(orig) => println!(
            "downcast::<i64> 失败，拿回原 Box，再 downcast::<i32> = {:?}",
            orig.downcast::<i32>().ok()
        ),
    }
    // 要求 'static；借用类型（含非 'static 引用）无法 Any
    println!(
        "trait 对象 vs Any：Any 是「运行时类型信息」的最小入口；更多功能优先用 enum 或 trait 方法"
    );

    println!("\n== 5. type_name：调试用，字符串格式不保证稳定 ==");
    println!("{}", type_name::<Vec<Option<&str>>>());
    println!("{}", type_name::<HashMap<String, Vec<u8>>>());
    println!("{}", type_name_of_val(&|x: i32| x + 1).contains("closure"));
    fn show<T>(_: &T) -> &'static str {
        type_name::<T>()
    }
    println!(
        "show(&3.5) = {}, show(&'c') = {}, show(&()) = {}",
        show(&3.5),
        show(&'c'),
        show(&())
    );

    println!("\n== 6. Borrow / Cow ==");
    let mut scores: HashMap<String, i32> = HashMap::new();
    scores.insert("ann".to_string(), 90);
    // get<Q>(&Q) where String: Borrow<Q>, Q: Hash+Eq。这里 Q = str
    println!(
        "scores.get(\"ann\") = {:?}（key 是 String，用 &str 查）",
        scores.get("ann")
    );
    fn is_borrowed<T: Borrow<str>>(t: T) -> usize {
        t.borrow().len()
    }
    println!(
        "Borrow<str>：String 和 &str 都行：{} {}",
        is_borrowed("abc"),
        is_borrowed(String::from("abcd"))
    );
    for s in ["no_space", "has space here"] {
        let c = normalize(s);
        let kind = match &c {
            Cow::Borrowed(_) => "Borrowed（零分配）",
            Cow::Owned(_) => "Owned（分配了）",
        };
        println!("  normalize({s:?}) = {c:?} → {kind}");
    }
    let mut c = Cow::Borrowed("abc");
    c.to_mut().push('d'); // 第一次写才克隆（Clone-on-Write）
    println!("to_mut 后 = {c}，是 Owned？{}", matches!(c, Cow::Owned(_)));
    let owned: String = normalize("x y").into_owned();
    println!("into_owned = {owned}");
    let t: String = "abc".to_owned(); // ToOwned：&str → String，&[T] → Vec<T>
    let v: Vec<i32> = [1, 2][..].to_owned();
    println!("ToOwned: {t} {:?}", v);

    println!("\n== 7. From / Into / TryFrom / FromStr / AsRef / Default ==");
    let w: Wrapper = 3u8.into(); // 实现 From 自动得到 Into
    println!(
        "From<u8> => {:?}；Wrapper::from(4) = {:?}",
        w,
        Wrapper::from(4)
    );
    println!(
        "i64::from(5i32) = {}，f64::from(3u8) = {}，char::from(65u8) = {}，u32::from('A') = {}",
        i64::from(5i32),
        f64::from(3u8),
        char::from(65u8),
        u32::from('A')
    );
    println!(
        "u8::try_from(300i32) = {:?}",
        u8::try_from(300i32).map_err(|e| e.to_string())
    );
    println!("u8::try_from(200i32) = {:?}", u8::try_from(200i32));
    let r: Result<u8, _> = 1000u32.try_into();
    println!("try_into 失败 = {:?}", r.is_err());
    println!(
        "Even::try_from(4) = {:?}；Even::try_from(5) = {:?}",
        Even::try_from(4),
        Even::try_from(5)
    );
    println!(
        "\"#ff8000\".parse::<Rgb>() = {:?}；\"ff\".parse::<Rgb>() = {:?}",
        "#ff8000".parse::<Rgb>(),
        "ff".parse::<Rgb>()
    );
    println!(
        "AsRef<str>：{} {}",
        print_len("abc"),
        print_len(String::from("hello"))
    );
    let inf: Result<i32, Infallible> = Ok(3);
    let Ok(three) = inf; // Infallible 是空枚举：Err 永不存在，所以 let 模式是 irrefutable
    println!("Infallible 解构 = {three}");
    println!(
        "Default：{:?} {:?} {:?} {:?}",
        i32::default(),
        String::default(),
        <Option<u8>>::default(),
        <(i32, bool)>::default()
    );
    #[derive(Debug, Default)]
    #[allow(dead_code)]
    enum Mode {
        Fast,
        #[default]
        Normal, // 枚举的 derive(Default) 靠 #[default] 指定变体
        Slow,
    }
    println!("#[default] 变体：{:?}", Mode::default());
    println!(
        "std::convert::identity：{:?}",
        [Some(1), None, Some(3)]
            .into_iter()
            .filter_map(std::convert::identity) // clippy 更推荐 flatten()；这里只是展示 identity 本身
            .collect::<Vec<_>>()
    );
}
