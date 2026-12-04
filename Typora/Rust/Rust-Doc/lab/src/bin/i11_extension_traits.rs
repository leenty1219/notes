//! 扩展 trait(Extension Trait)、blanket impl、newtype 绕孤儿规则、模板方法、标记 trait。
//!
//! 运行: `cargo run -p lab --bin i11_extension_traits`
//!
//! 观察输出:
//! - `== 1 ==`: 给外部类型 `str` 加方法 (`StrExt`)，用法和自带方法一模一样，
//!   但必须 `use`(这里同文件所以自动在作用域内) 才能调用。
//! - `== 2 ==`: `IteratorExt: Iterator` + `impl<I: Iterator> IteratorExt for I {}`:
//!   所有迭代器一次性获得新适配器 `every_nth` / `collect_sorted`。
//! - `== 3 ==`: blanket impl `impl<T: Debug> Describe for T`，连 `i32`、`Vec` 都有了。
//! - `== 4 ==`: 孤儿规则: 不能 `impl Display for Vec<String>`，用 newtype 包一层。
//! - `== 5 ==`: 默认方法当"模板方法"，实现者只填空。
//! - `== 6 ==`: 标记 trait (marker trait) 与 `Option` / `Result` 的扩展。
//! - `== 7 ==`: 两个 trait 同名方法冲突，用完全限定语法消歧。
//!
//! 试着改改:
//! 1. 把 `trait IteratorExt: Iterator {` 的超 trait `: Iterator` 去掉:
//!    E0220 `associated type `Item` not found for `Self``，因为默认方法里不再知道 Self 是迭代器。
//! 2. 在 `StrExt` 里新增 `fn len(&self) -> usize;` 并给 str 实现它 (返回 999):
//!    `"abc".len()` 仍调用 str 的**固有方法**，你的 trait 方法被悄悄忽略，只有一个 `never used` 警告。
//!    这就是扩展 trait 取名要避开标准库方法的原因。
//! 3. 在 `section_conflict` 里删掉 `impl Person { fn fly .. }`:
//!    `p.fly()` 变成 E0034 `multiple applicable items in scope`，改用 `Pilot::fly(&p)` 消歧。
//! 4. 在文件里加 `impl Display for Vec<String> {..}`: E0117 `only traits defined in the current crate
//!    can be implemented for types defined outside of the crate` (孤儿规则)。
//! 5. 取消 `section_marker_and_result` 里 `send_to(&String::from("x"))` 的注释:
//!    E0277 `the trait bound `String: Validated` is not satisfied`。

use std::collections::BTreeSet;
use std::fmt::{self, Debug, Display};

// ---------------------------------------------------------------------------
// 1. 给外部类型 str 加方法
// ---------------------------------------------------------------------------

/// 扩展 trait 的命名惯例: `XxxExt`。
/// 先给 trait 一个**不容易和标准库撞名**的方法名。
trait StrExt {
    fn is_blank(&self) -> bool;
    fn truncate_chars(&self, max: usize) -> &str;
    fn title_case(&self) -> String;
}

impl StrExt for str {
    fn is_blank(&self) -> bool {
        self.trim().is_empty()
    }

    /// 按字符(而不是字节)截断，永远落在 char 边界上。
    fn truncate_chars(&self, max: usize) -> &str {
        match self.char_indices().nth(max) {
            Some((byte_idx, _)) => &self[..byte_idx],
            None => self,
        }
    }

    fn title_case(&self) -> String {
        self.split_whitespace()
            .map(|w| {
                let mut cs = w.chars();
                match cs.next() {
                    Some(first) => first
                        .to_uppercase()
                        .chain(cs.flat_map(char::to_lowercase))
                        .collect(),
                    None => String::new(),
                }
            })
            .collect::<Vec<String>>()
            .join(" ")
    }
}

fn section_str_ext() {
    println!("== 1. StrExt: 给 str 加方法 ==");
    println!("  \"  \\t\".is_blank()          = {}", "  \t".is_blank());
    println!(
        "  \"héllo wörld\".truncate_chars(4) = {:?}",
        "héllo wörld".truncate_chars(4)
    );
    println!(
        "  \"你好，世界\".truncate_chars(3)    = {:?}",
        "你好，世界".truncate_chars(3)
    );
    println!(
        "  \"hELLO rUST wORLD\".title_case()  = {:?}",
        "hELLO rUST wORLD".title_case()
    );
    // String 通过 Deref 自动 &String -> &str，也能直接调用
    let owned = String::from("   ");
    println!("  String 也行: {}", owned.is_blank());
}

// ---------------------------------------------------------------------------
// 2. IteratorExt: 所有迭代器的扩展
// ---------------------------------------------------------------------------

/// 每隔 n 个取一个的适配器。惯例: 返回自己的结构体，而不是 `impl Iterator`，
/// 这样调用者能在类型签名里写出它，并且可以为它实现更多 trait。
struct EveryNth<I> {
    iter: I,
    step: usize,
}

impl<I: Iterator> Iterator for EveryNth<I> {
    type Item = I::Item;

    fn next(&mut self) -> Option<I::Item> {
        let item = self.iter.next();
        // 跳过 step-1 个
        for _ in 1..self.step {
            self.iter.next();
        }
        item
    }
}

/// 超 trait `: Iterator` 让默认方法里能直接用 `self.next()`。
trait IteratorExt: Iterator {
    /// 每隔 `step` 个取一个(从第 0 个开始)。`step == 0` 会 panic: 文档里要写 `# Panics`。
    fn every_nth(self, step: usize) -> EveryNth<Self>
    where
        Self: Sized,
    {
        assert!(step > 0, "step must be positive");
        EveryNth { iter: self, step }
    }

    /// 收集并排序去重，一步到位。
    fn collect_sorted_unique(self) -> Vec<Self::Item>
    where
        Self: Sized,
        Self::Item: Ord,
    {
        self.collect::<BTreeSet<_>>().into_iter().collect()
    }
}

// blanket impl: 一行代码给**所有**迭代器加上方法。
// 注意 `?Sized` 不需要: `Iterator` 本身要求 Sized 才能用适配器。
impl<I: Iterator> IteratorExt for I {}

fn section_iterator_ext() {
    println!("\n== 2. IteratorExt: 一次 blanket impl，所有迭代器受益 ==");
    let v: Vec<_> = (0..20).every_nth(5).collect();
    println!("  (0..20).every_nth(5)        = {v:?}");
    let v: String = "abcdefghij".chars().every_nth(3).collect();
    println!("  \"abcdefghij\".chars().every_nth(3) = {v:?}");
    let v = vec![5, 3, 5, 1, 3, 9].into_iter().collect_sorted_unique();
    println!("  [5,3,5,1,3,9].collect_sorted_unique() = {v:?}");
    // 链式: 和标准适配器无缝组合
    let v = (1..=30)
        .filter(|n| n % 2 == 0)
        .every_nth(3)
        .map(|n| n * n)
        .collect_sorted_unique();
    println!("  链式组合                      = {v:?}");
}

// ---------------------------------------------------------------------------
// 3. blanket impl: 为满足约束的所有类型实现
// ---------------------------------------------------------------------------

trait Describe {
    fn describe(&self) -> String;
}

// 所有 Debug 类型自动有 describe()。标准库同类例子: `impl<T: Display> ToString for T`。
impl<T: Debug + ?Sized> Describe for T {
    fn describe(&self) -> String {
        format!("<{}> {:?}", std::any::type_name_of_val(self), self)
    }
}

fn section_blanket() {
    println!("\n== 3. blanket impl: impl<T: Debug> Describe for T ==");
    println!("  {}", 42.describe());
    println!("  {}", "hi".describe());
    println!("  {}", vec![Some(1), None].describe());
    println!("  {}", (1, 'x').describe());
    // ToString 就是标准库自己的 blanket impl: impl<T: Display + ?Sized> ToString for T
    println!("  3.5.to_string() = {:?}", 3.5.to_string());
}

// ---------------------------------------------------------------------------
// 4. newtype 绕孤儿规则
// ---------------------------------------------------------------------------

/// 孤儿规则(orphan rule): impl 一个 trait 时，trait 或类型至少有一个是本 crate 的。
/// `impl Display for Vec<String>` 两个都是外来的 => E0117。包一层 newtype 就合法了。
struct Lines(Vec<String>);

impl Display for Lines {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (i, line) in self.0.iter().enumerate() {
            if i > 0 {
                writeln!(f)?;
            }
            write!(f, "{:>2}| {line}", i + 1)?;
        }
        Ok(())
    }
}

// 让 newtype 用起来像 Vec: 只暴露需要的，别无脑 Deref (见 i19_deref_newtype)
impl FromIterator<String> for Lines {
    fn from_iter<T: IntoIterator<Item = String>>(iter: T) -> Self {
        Lines(iter.into_iter().collect())
    }
}

fn section_newtype() {
    println!("\n== 4. newtype 绕孤儿规则 ==");
    let lines: Lines = ["first", "second", "third"]
        .into_iter()
        .map(String::from)
        .collect();
    println!("{lines}");
}

// ---------------------------------------------------------------------------
// 5. 默认方法 = 模板方法 (template method)
// ---------------------------------------------------------------------------

trait Report {
    // 必须实现的"填空"
    fn title(&self) -> String;
    fn rows(&self) -> Vec<(String, f64)>;

    // 可选覆盖的"钩子"
    fn footer(&self) -> Option<String> {
        None
    }

    // 骨架: 固定流程，调用上面的钩子。通常**不**覆盖。
    fn render(&self) -> String {
        let mut out = format!("# {}\n", self.title());
        let mut total = 0.0;
        for (name, value) in self.rows() {
            out.push_str(&format!("- {name}: {value:.2}\n"));
            total += value;
        }
        out.push_str(&format!("total = {total:.2}"));
        if let Some(f) = self.footer() {
            out.push_str(&format!("\n{f}"));
        }
        out
    }
}

struct Groceries;
struct Salary;

impl Report for Groceries {
    fn title(&self) -> String {
        "groceries".into()
    }
    fn rows(&self) -> Vec<(String, f64)> {
        vec![("milk".into(), 3.5), ("bread".into(), 2.25)]
    }
}

impl Report for Salary {
    fn title(&self) -> String {
        "salary".into()
    }
    fn rows(&self) -> Vec<(String, f64)> {
        vec![("base".into(), 1000.0)]
    }
    fn footer(&self) -> Option<String> {
        Some("(before tax)".into())
    }
}

fn section_template() {
    println!("\n== 5. 默认方法当模板方法 ==");
    println!("{}", Groceries.render());
    println!("{}", Salary.render());
}

// ---------------------------------------------------------------------------
// 6. 标记 trait + Option/Result 扩展
// ---------------------------------------------------------------------------

/// 标记 trait(marker trait): 没有方法，只"贴标签"。
/// 用来在泛型约束里表达"这类型满足某个不变量"。
trait Validated {}

struct Email(String);
impl Validated for Email {}

fn send_to<T: Validated + AsRef<str>>(to: &T) {
    println!("  发送给 {}", to.as_ref());
}
impl AsRef<str> for Email {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

/// 给 Result 加一个"记录错误后丢弃"的方法，是最常见的扩展 trait 之一。
trait ResultExt<T> {
    fn log_err(self, ctx: &str) -> Option<T>;
}

impl<T, E: Display> ResultExt<T> for Result<T, E> {
    fn log_err(self, ctx: &str) -> Option<T> {
        match self {
            Ok(v) => Some(v),
            Err(e) => {
                println!("  [log] {ctx}: {e}");
                None
            }
        }
    }
}

fn section_marker_and_result() {
    println!("\n== 6. 标记 trait 与 ResultExt ==");
    send_to(&Email("a@b.c".into()));
    // send_to(&String::from("x"));  // E0277: String 没实现 Validated
    let a = "12".parse::<i32>().log_err("解析 a");
    let b = "zz".parse::<i32>().log_err("解析 b");
    println!("  a={a:?} b={b:?}");
}

// ---------------------------------------------------------------------------
// 7. 同名方法冲突
// ---------------------------------------------------------------------------

trait Pilot {
    fn fly(&self) -> String;
}
trait Wizard {
    fn fly(&self) -> String;
}
struct Person;
impl Pilot for Person {
    fn fly(&self) -> String {
        "captain speaking".into()
    }
}
impl Wizard for Person {
    fn fly(&self) -> String {
        "up!".into()
    }
}
impl Person {
    fn fly(&self) -> String {
        "*waving arms furiously*".into()
    }
}

fn section_conflict() {
    println!("\n== 7. 同名方法: 固有方法优先，其余用完全限定语法 ==");
    let p = Person;
    println!("  p.fly()            = {}", p.fly());
    println!("  Pilot::fly(&p)     = {}", Pilot::fly(&p));
    println!(
        "  <Person as Wizard>::fly(&p) = {}",
        <Person as Wizard>::fly(&p)
    );
}

fn main() {
    section_str_ext();
    section_iterator_ext();
    section_blanket();
    section_newtype();
    section_template();
    section_marker_and_result();
    section_conflict();
}
