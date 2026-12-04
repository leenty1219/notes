//! # c10_lifetime_hrtb：高阶 trait 约束 `for<'a>` 与闭包
//!
//! 运行：`cargo run -p lab --bin c10_lifetime_hrtb`
//!
//! 观察：`F: Fn(&str) -> &str` 其实就是 `F: for<'a> Fn(&'a str) -> &'a str`（省略规则在 Fn 括号语法里同样生效）。
//!
//! 一句话：`for<'a>` = “对于**任意**生命周期 'a 都成立”，而不是某一个调用者选定的 'a。
//!
//! ## 试着改改
//! 1. 把 `apply_both` 的约束改成 `fn apply<'a, F: Fn(&'a str) -> &'a str>(f: F)`（'a 由调用者固定）：函数内用局部 `String` 调用 `f` 时 E0597。
//! 2. 写 `let f = |x| x;` 先后传入两个不同生命周期的 `&str`：闭包参数类型被首次调用“钉死”，E0597。
//! 3. 写 `let c = |s: &str| s;`：`lifetime may not live long enough`（闭包返回借用的推断很弱，改用 `fn` 项或 `Box<dyn for<'a> Fn..>` 标注）。
//! 4. 把 `Pipeline` 里的 `Stage` 改成 `Box<dyn Fn(&str) -> &str>`：仍然通过（省略规则在 `Fn()` 括号里同样生效，等价于 `for<'a>`）。
//!

use std::collections::HashMap;

// ---------- 最常见：Fn(&T) -> &U，隐含 HRTB ----------
fn apply_both<F>(f: F) -> (usize, usize)
where
    F: for<'x> Fn(&'x str) -> &'x str, // 与 `F: Fn(&str) -> &str` 完全等价
{
    // 注意：两个局部字符串生命周期各不相同，f 必须“对任意生命周期”都能用
    let a = String::from("hello world");
    let r1 = f(&a).len();
    let r2 = {
        let b = String::from("short");
        f(&b).len()
    };
    (r1, r2)
}

// ---------- 返回借用输入的闭包：用 fn 项比用闭包字面量更容易让推断成功 ----------
fn trim_it(s: &str) -> &str {
    s.trim()
}

// ---------- HRTB 用在 trait 约束的另一端 ----------
/// “任何能解析任意 &'a str 的类型”：Parser 对每个 'a 都有实现。
trait Parser<'a> {
    type Out;
    fn parse(&self, s: &'a str) -> Self::Out;
}
struct FirstWord;
impl<'a> Parser<'a> for FirstWord {
    type Out = &'a str;
    fn parse(&self, s: &'a str) -> &'a str {
        s.split_whitespace().next().unwrap_or("")
    }
}
/// `for<'a> P: Parser<'a>`：P 必须对所有 'a 实现 Parser，这样函数内部才能用局部生命周期。
fn parse_two<P>(p: &P) -> (usize, usize)
where
    P: for<'a> Parser<'a>,
    for<'a> <P as Parser<'a>>::Out: AsRef<str>,
{
    let a = String::from("one two");
    let n1 = p.parse(&a).as_ref().len();
    let n2 = {
        let b = String::from("three four");
        p.parse(&b).as_ref().len()
    };
    (n1, n2)
}

type Stage = Box<dyn for<'a> Fn(&'a str) -> &'a str>;

// ---------- 存放 HRTB 闭包：Box<dyn for<'a> Fn(&'a str) -> &'a str> ----------
struct Pipeline {
    stages: Vec<Stage>,
}
impl Pipeline {
    fn run<'s>(&self, input: &'s str) -> &'s str {
        self.stages.iter().fold(input, |acc, f| f(acc))
    }
}

// ---------- 函数指针类型也能带 for ----------
fn call_ptr(f: for<'a> fn(&'a str) -> &'a str, s: &str) -> usize {
    f(s).len()
}

fn main() {
    println!("[步骤1] 闭包/函数满足 for<'x> Fn(&'x str) -> &'x str");
    println!("  trim_it       -> {:?}", apply_both(trim_it));
    println!("  闭包 |s| &s[1..] -> {:?}", apply_both(|s| &s[1..]));

    println!("[步骤2] Parser<'a> + for<'a>");
    println!("  parse_two(FirstWord) = {:?}", parse_two(&FirstWord));

    println!("[步骤3] Box<dyn for<'a> Fn(&'a str) -> &'a str>");
    let p = Pipeline {
        stages: vec![
            Box::new(|s| s.trim()),
            Box::new(|s| s.trim_start_matches('#')),
            Box::new(|s| s.split(' ').next().unwrap_or(s)),
        ],
    };
    let input = String::from("  ##title rest of line ");
    println!("  run = {:?}", p.run(&input));

    println!("[步骤4] 函数指针 for<'a> fn(&'a str) -> &'a str");
    println!("  call_ptr = {}", call_ptr(trim_it, "  x  "));

    println!("[步骤5] 存进 HashMap 的处理器表");
    let mut table: HashMap<&str, Stage> = HashMap::new();
    table.insert("trim", Box::new(|s| s.trim()));
    table.insert("first", Box::new(|s| s.split(',').next().unwrap_or("")));
    let mut keys: Vec<_> = table.keys().copied().collect();
    keys.sort();
    for k in keys {
        println!("  {k}(\"  a,b \") = {:?}", table[k]("  a,b "));
    }
}
