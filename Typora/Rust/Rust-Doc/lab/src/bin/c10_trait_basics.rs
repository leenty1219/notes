//! # c10_trait_basics：定义 / 实现 trait、默认实现、impl Trait、trait bound、where、条件实现、blanket impl
//!
//! 运行：`cargo run -p lab --bin c10_trait_basics`
//!
//! 观察：同一个 trait 可以给不同类型实现；默认方法可以被覆盖；`impl<T: Display> Describe for T` 让所有可打印类型自动获得新方法。
//!
//! ## 试着改改
//! 1. 删掉 `impl Summary for Tweet` 里的 `summarize_author`：E0046（缺少必须实现的项）。
//! 2. 在 `notify_both` 里把 `T: Summary + Display` 改成只有 `Summary`，再用 `{}` 打印：E0277。
//! 3. 给 `Vec<i32>` 实现标准库的 `Display`：E0117（孤儿规则：外部 trait + 外部类型）。
//! 4. 把 `returns_summarizable(true)` 的两个分支返回不同类型：E0308（`impl Trait` 只能代表一个具体类型）。

use std::fmt::{self, Display};

// ---------- 定义 trait ----------
trait Summary {
    /// 必须实现的方法（没有函数体）。
    fn summarize_author(&self) -> String;

    /// 带默认实现的方法：实现者可以不写，也可以覆盖。默认实现里可以调用其它方法。
    fn summarize(&self) -> String {
        format!("(阅读更多来自 {} ……)", self.summarize_author())
    }
}

struct Article {
    title: String,
    author: String,
}
struct Tweet {
    username: String,
    content: String,
}

impl Summary for Article {
    fn summarize_author(&self) -> String {
        self.author.clone()
    }
    // 覆盖默认实现
    fn summarize(&self) -> String {
        format!("《{}》 by {}", self.title, self.author)
    }
}
impl Summary for Tweet {
    fn summarize_author(&self) -> String {
        format!("@{}", self.username)
    }
    // 不覆盖 summarize：使用默认实现
}

// ---------- trait 作参数 ----------
/// 语法糖写法：`impl Trait`。每个 `impl Trait` 参数是各自独立的匿名泛型。
fn notify(item: &impl Summary) {
    println!("  速报！{}", item.summarize());
}

/// 完整写法：trait bound。需要“两个参数必须同类型”时必须用它。
fn notify_same<T: Summary>(a: &T, b: &T) {
    println!(
        "  同类型：{} / {}",
        a.summarize_author(),
        b.summarize_author()
    );
}

/// 多个约束用 `+`。
fn notify_both<T: Summary + Display>(item: &T) {
    println!("  Display={item}  Summary={}", item.summarize());
}

/// 约束太长时用 where 子句，把签名主体与约束分开。
fn compare<T, U>(t: &T, u: &U) -> String
where
    T: Summary + Display,
    U: Summary + Clone,
{
    format!("{} vs {}", t, u.summarize_author())
}

impl Display for Tweet {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Tweet<{}>", self.username)
    }
}
impl Clone for Tweet {
    fn clone(&self) -> Self {
        Tweet {
            username: self.username.clone(),
            content: self.content.clone(),
        }
    }
}

// ---------- 返回 impl Trait ----------
/// 调用者只知道“它实现了 Summary”，具体类型被隐藏。
fn returns_summarizable() -> impl Summary {
    Tweet {
        username: "rustlang".into(),
        content: "Rust 1.97 发布".into(),
    }
}

/// 返回闭包 / 迭代器是 `impl Trait` 最常见的用途（闭包类型无法书写）。
fn make_adder(n: i32) -> impl Fn(i32) -> i32 {
    move |x| x + n
}
fn evens_squared(limit: u32) -> impl Iterator<Item = u32> {
    (0..limit).filter(|x| x % 2 == 0).map(|x| x * x)
}

// ---------- 条件方法实现 ----------
struct Pair<T> {
    x: T,
    y: T,
}
impl<T> Pair<T> {
    fn new(x: T, y: T) -> Self {
        Self { x, y }
    }
}
// 只有当 T 同时实现 Display 和 PartialOrd 时才有 cmp_display。
impl<T: Display + PartialOrd> Pair<T> {
    fn cmp_display(&self) {
        if self.x >= self.y {
            println!("  最大的是 x = {}", self.x);
        } else {
            println!("  最大的是 y = {}", self.y);
        }
    }
}

// ---------- blanket impl ----------
trait Describe {
    fn describe(&self) -> String;
}
/// 为所有实现了 Display 的类型实现 Describe。标准库的 `impl<T: Display> ToString for T` 就是这样。
impl<T: Display> Describe for T {
    fn describe(&self) -> String {
        format!("「{self}」(长度 {})", self.to_string().chars().count())
    }
}

fn main() {
    let article = Article {
        title: "泛型与 trait".into(),
        author: "Ferris".into(),
    };
    let tweet = Tweet {
        username: "horse_ebooks".into(),
        content: "hello".into(),
    };

    println!("[步骤1] 默认实现 vs 覆盖");
    println!("  article: {}", article.summarize());
    println!(
        "  tweet:   {}（content 字段长度 {}）",
        tweet.summarize(),
        tweet.content.len()
    );

    println!("[步骤2] impl Trait 参数 / trait bound / 多重约束 / where");
    notify(&article);
    notify_same(&tweet, &tweet.clone());
    notify_both(&tweet);
    println!("  {}", compare(&tweet, &tweet.clone()));

    println!("[步骤3] 返回 impl Trait");
    println!("  {}", returns_summarizable().summarize());
    let add5 = make_adder(5);
    println!("  add5(10) = {}", add5(10));
    println!(
        "  evens_squared(10) = {:?}",
        evens_squared(10).collect::<Vec<_>>()
    );

    println!("[步骤4] 条件方法：Pair<i32> 有 cmp_display，Pair<Tweet> 没有");
    Pair::new(3, 9).cmp_display();
    Pair::new("pear", "apple").cmp_display();
    let _no_cmp = Pair::new(tweet.clone(), tweet.clone()); // 可以创建，但调用不了 cmp_display

    println!("[步骤5] blanket impl：所有 Display 类型自动有 describe()");
    println!("  {}", 42.describe());
    println!("  {}", "你好".describe());
    println!("  {}", 3.5f32.describe());
    println!("  {}", tweet.describe());
}
