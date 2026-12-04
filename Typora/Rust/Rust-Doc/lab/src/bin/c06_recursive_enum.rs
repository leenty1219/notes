//! # c06_recursive_enum：递归枚举必须用 `Box`——Cons 链表与算术表达式树
//!
//! 运行：`cargo run -p lab --bin c06_recursive_enum`
//!
//! ## 观察什么
//! - 直接写 `enum List { Cons(i32, List), Nil }` 是 E0072：大小无限，编译器没法决定要分配多少栈空间。
//! - 用 `Box<List>` 把递归的部分放到堆上，栈上只存一个固定大小的指针。
//! - 表达式树 `Expr`：用递归枚举 + `match` 写求值器、打印器、简化器，这是函数式风格最典型的用法。
//! - `Box` 的内容要用 `*` 或 `as_ref()` 取出来再匹配。
//!
//! ## 试着改改
//! 1. 把 `Cons(i32, Box<List>)` 里的 Box 去掉 → E0072（recursive type `List` has infinite size）。
//! 2. 给 `Expr` 新增 `Mul` 变体但不改 `eval` → E0004（non-exhaustive patterns）。
//! 3. 给 `Expr` 加 `Div`，并让 `eval` 返回 `Option<i64>`/`Result` 处理除零。
//! 4. 在 `simplify` 里新增规则：`x * 1 = x`。

use std::fmt;

fn step(n: u32, title: &str) {
    println!("\n── 步骤 {n}：{title} ──");
}

// ── 1. Cons List（函数式语言经典链表）──
#[derive(Debug)]
enum List {
    Cons(i32, Box<List>),
    Nil,
}

use List::{Cons, Nil};

impl List {
    fn sum(&self) -> i32 {
        match self {
            Cons(v, rest) => v + rest.sum(), // rest: &Box<List>，方法调用自动解引用
            Nil => 0,
        }
    }

    fn len(&self) -> usize {
        match self {
            Cons(_, rest) => 1 + rest.len(),
            Nil => 0,
        }
    }

    /// 头插法：拿走旧链表的所有权，作为新节点的尾巴。
    fn push_front(self, v: i32) -> List {
        Cons(v, Box::new(self))
    }
}

// ── 2. 算术表达式树 ──
#[derive(Debug, Clone, PartialEq)]
enum Expr {
    Num(i64),
    Var(&'static str),
    Neg(Box<Expr>),
    Add(Box<Expr>, Box<Expr>),
    Mul(Box<Expr>, Box<Expr>),
}

use Expr::*;

// 给构造器取短名字，免得到处写 Box::new
fn num(n: i64) -> Box<Expr> {
    Box::new(Num(n))
}
fn var(name: &'static str) -> Box<Expr> {
    Box::new(Var(name))
}

impl Expr {
    /// 求值：env 提供变量。返回 Option 表示变量可能未定义。
    fn eval(&self, env: &dyn Fn(&str) -> Option<i64>) -> Option<i64> {
        Some(match self {
            Num(n) => *n,
            Var(name) => env(name)?,
            Neg(e) => -e.eval(env)?,
            Add(a, b) => a.eval(env)? + b.eval(env)?,
            Mul(a, b) => a.eval(env)? * b.eval(env)?,
        })
    }

    /// 化简：0 + x = x，x * 1 = x，x * 0 = 0，--x = x。消耗 self，递归重建。
    fn simplify(self) -> Expr {
        match self {
            Neg(inner) => match inner.simplify() {
                Neg(x) => *x, // 双重取反：*x 把 Box 里的值搬出来
                Num(n) => Num(-n),
                other => Neg(Box::new(other)),
            },
            Add(a, b) => match (a.simplify(), b.simplify()) {
                (Num(0), x) | (x, Num(0)) => x,
                (Num(x), Num(y)) => Num(x + y),
                (x, y) => Add(Box::new(x), Box::new(y)),
            },
            Mul(a, b) => match (a.simplify(), b.simplify()) {
                (Num(0), _) | (_, Num(0)) => Num(0),
                (Num(1), x) | (x, Num(1)) => x,
                (Num(x), Num(y)) => Num(x * y),
                (x, y) => Mul(Box::new(x), Box::new(y)),
            },
            leaf => leaf, // Num / Var 原样返回
        }
    }

    fn depth(&self) -> usize {
        match self {
            Num(_) | Var(_) => 1,
            Neg(e) => 1 + e.depth(),
            Add(a, b) | Mul(a, b) => 1 + a.depth().max(b.depth()),
        }
    }
}

impl fmt::Display for Expr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Num(n) => write!(f, "{n}"),
            Var(v) => write!(f, "{v}"),
            Neg(e) => write!(f, "-({e})"),
            Add(a, b) => write!(f, "({a} + {b})"),
            Mul(a, b) => write!(f, "({a} * {b})"),
        }
    }
}

fn main() {
    println!("=== 递归枚举 ===");

    step(1, "Cons List：Box 让递归类型有确定大小");
    let list = Cons(1, Box::new(Cons(2, Box::new(Cons(3, Box::new(Nil))))));
    println!("  {list:?}");
    println!("  sum = {}，len = {}", list.sum(), list.len());
    let list = list.push_front(0);
    println!(
        "  push_front(0) 之后 sum = {}，len = {}",
        list.sum(),
        list.len()
    );
    println!(
        "  size_of::<List>() = {} 字节（i32 + Box 指针 + 标签，固定大小，与链表长度无关）",
        size_of::<List>()
    );
    println!(
        "  Box<List> = {} 字节（就是个指针）",
        size_of::<Box<List>>()
    );
    println!(
        "  ⚠ 真实项目不要这样写链表：Vec / VecDeque 更快；链表只是教学例子（见 \"Learning Rust With Entirely Too Many Linked Lists\"）。"
    );

    step(2, "表达式树：构造、打印、求值");
    // (x + 0) * (2 + 3) + -(-y)
    let e = Add(
        Box::new(Mul(
            Box::new(Add(var("x"), num(0))),
            Box::new(Add(num(2), num(3))),
        )),
        Box::new(Neg(Box::new(Neg(var("y"))))),
    );
    println!("  表达式：{e}");
    println!("  树深度：{}", e.depth());
    let env = |name: &str| match name {
        "x" => Some(4),
        "y" => Some(7),
        _ => None,
    };
    println!("  x=4, y=7 求值 = {:?}", e.eval(&env));
    let only_x = |name: &str| if name == "x" { Some(4) } else { None };
    println!(
        "  只定义 x 时求值 = {:?}（y 未定义 → ? 提前返回 None）",
        e.eval(&only_x)
    );

    step(3, "化简：模式匹配 + 所有权转移（*box 搬出内容）");
    let simplified = e.clone().simplify();
    println!("  化简后：{simplified}");
    println!("  求值结果不变：{:?}", simplified.eval(&env));
    println!("  化简后树深度：{}", simplified.depth());
    println!("  --5 化简：{}", Neg(Box::new(Neg(num(5)))).simplify());
    println!("  x * 0 化简：{}", Mul(var("x"), num(0)).simplify());

    step(4, "Box 的用法速记");
    let b = Box::new(5);
    println!("  Box::new(5) 的值：*b = {}（解引用）", *b);
    let moved_out: i32 = *b; // 对 Box 解引用可以把值「搬出来」（Box 特有的能力，普通引用做不到）
    println!("  搬出来的值：{moved_out}");
    println!("  Box 的详细讨论见 ch15-smart-pointers.md");

    println!("\n=== 结束 ===");
}
