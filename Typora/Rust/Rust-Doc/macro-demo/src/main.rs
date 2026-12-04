//! 三种过程宏的使用方。
//!
//! 运行：`cargo run -p macro-demo`
//! 观察：
//! 1. `Person::describe()` 的内容是编译期生成的字符串（secret 字段被 skip，nick 被重命名）。
//! 2. `#[timed]` 函数返回值不变，只多打一行耗时。
//! 3. `sql!` 在编译期拼好字符串。
//!
//! 试着改改：
//! - 把 `sql!(select ... )` 的 `from` 改成 `form`：编译错误，指向 `form` 这个词。
//! - 给 `#[derive(Describe)]` 加到一个 enum 上：报 "Describe 不支持 enum"。
//! - 在字段上写 `#[describe(foo)]`：报 "未知的 describe 选项"。
//! - 查看展开：见 docs/ch20-macros.md（nightly 的 `-Zunpretty=expanded` 或 cargo expand）。

use macro_derive::{Describe, sql, timed};

#[derive(Describe)]
#[allow(dead_code)]
struct Person {
    name: String,
    age: u8,
    #[describe(skip)]
    secret: String,
    #[describe(rename = "昵称")]
    nick: Option<String>,
}

#[derive(Describe)]
#[allow(dead_code)]
struct Wrapper<T: Clone> {
    inner: Vec<T>,
}

#[timed]
fn sum_to(n: u64) -> u64 {
    (1..=n).sum()
}

#[timed("带标签的函数")]
fn early_return(x: i32) -> i32 {
    if x < 0 {
        return 0; // 闭包包装保证 return 也能计时
    }
    x * 2
}

fn main() {
    println!("== 1. 派生宏 Describe ==");
    println!("{}", Person::describe());
    println!("字段名: {:?}", Person::FIELD_NAMES);
    println!("{}", Wrapper::<i32>::describe());

    println!("== 2. 属性宏 #[timed] ==");
    println!("sum_to(1_000_000) = {}", sum_to(1_000_000));
    println!("early_return(-5) = {}", early_return(-5));

    println!("== 3. 函数式宏 sql! ==");
    println!("{}", sql!(select name, age from users));
    println!("{}", sql!(SELECT id FROM orders WHERE status = "paid"));
    println!("{}", sql!(select a from t where n = 42));
}
