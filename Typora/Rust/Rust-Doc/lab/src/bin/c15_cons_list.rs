//! # c15_cons_list：递归类型必须用 Box，cons list 与表达式树
//!
//! 运行：`cargo run -p lab --bin c15_cons_list`
//!
//! ## 观察什么
//! - 编译器要求每个类型的大小在编译期已知，直接递归的 enum 大小是「无穷大」；加一层 `Box` 就变成固定大小。
//! - 打印 `size_of::<List>()`：不管链表有多长，`List` 值本身永远一样大，后续节点都在堆上。
//! - 用 `match` 递归遍历 cons list（求和、求长度、转成字符串）。
//! - 表达式树 `Expr`：`Box<Expr>` 是编译器 AST / 解释器里最常见的递归结构，求值与格式化都是递归 `match`。
//! - 递归 drop：链表很长时，默认的递归 drop 可能栈溢出，本程序演示手写迭代 drop 的写法。
//!
//! ## 试着改改
//! 1. 把 `List` 里的 `Box<List>` 改成 `List`（去掉 Box）→ 编译错误 E0072（recursive type has infinite size）。
//! 2. 把 `Box<List>` 改成 `&List` 并想想生命周期：能不能写出一个长度运行时才定的链表？（提示：很难，所有权不在链表里）
//! 3. 给 `Expr` 加一个 `Neg(Box<Expr>)` 变体，让 `eval` 与 `show` 的 `match` 报 E0004（未穷尽），再补全。
//! 4. 把步骤 5 的 `LEN` 调到 1_000_000，并删掉 `impl Drop for Stack`，用 debug 构建运行，观察栈溢出。

use std::mem::size_of;

fn step(n: u32, title: &str) {
    println!("\n── [{n}] {title} ──");
}

/// 经典 cons list（来自 Lisp）：要么是 `Cons(值, 剩下的链表)`，要么是 `Nil`。
/// 没有 Box 的话，List 里要放一个 List，里面又要放一个 List……大小算不出来（E0072）。
#[derive(Debug)]
enum List {
    Cons(i32, Box<List>),
    Nil,
}

use List::{Cons, Nil};

impl List {
    fn sum(&self) -> i32 {
        match self {
            Cons(v, rest) => v + rest.sum(), // rest 是 &Box<List>，自动解引用调用 sum
            Nil => 0,
        }
    }

    fn len(&self) -> usize {
        match self {
            Cons(_, rest) => 1 + rest.len(),
            Nil => 0,
        }
    }

    fn render(&self) -> String {
        match self {
            Cons(v, rest) => format!("{v} -> {}", rest.render()),
            Nil => "Nil".to_string(),
        }
    }
}

/// 表达式树：二元运算的左右子树都是 Box<Expr>。
#[derive(Debug)]
enum Expr {
    Num(f64),
    Add(Box<Expr>, Box<Expr>),
    Mul(Box<Expr>, Box<Expr>),
    Div(Box<Expr>, Box<Expr>),
}

use Expr::{Add, Div, Mul, Num};

/// 求值：除以 0 返回 Err，用 `?` 往上传。
fn eval(e: &Expr) -> Result<f64, String> {
    Ok(match e {
        Num(n) => *n,
        Add(a, b) => eval(a)? + eval(b)?,
        Mul(a, b) => eval(a)? * eval(b)?,
        Div(a, b) => {
            let d = eval(b)?;
            if d == 0.0 {
                return Err("除数为 0".to_string());
            }
            eval(a)? / d
        }
    })
}

fn show(e: &Expr) -> String {
    match e {
        Num(n) => format!("{n}"),
        Add(a, b) => format!("({} + {})", show(a), show(b)),
        Mul(a, b) => format!("({} * {})", show(a), show(b)),
        Div(a, b) => format!("({} / {})", show(a), show(b)),
    }
}

/// 步骤 5 用：一个只有 Box 链的栈，演示「长链表递归 drop 会爆栈」以及迭代 drop 的写法。
struct Node {
    #[allow(dead_code)] // 只为占位，演示用
    val: u32,
    next: Option<Box<Node>>,
}

struct Stack {
    head: Option<Box<Node>>,
}

impl Drop for Stack {
    fn drop(&mut self) {
        // 默认的 drop 会递归：释放 head → 释放 head.next → ……每层占一个栈帧。
        // 这里手动循环：每次把下一个节点 take 出来，当前节点离开作用域时 next 已是 None，不再递归。
        let mut cur = self.head.take();
        while let Some(mut node) = cur {
            cur = node.next.take();
        }
    }
}

fn main() {
    step(1, "构造 cons list：1 -> 2 -> 3 -> Nil");
    let list = Cons(1, Box::new(Cons(2, Box::new(Cons(3, Box::new(Nil))))));
    println!("    Debug 输出：{list:?}");
    println!("    render：{}", list.render());
    println!("    sum = {}，len = {}", list.sum(), list.len());

    step(2, "List 的大小不随长度变化");
    let short = Cons(1, Box::new(Nil));
    println!(
        "    size_of::<List>() = {} 字节（i32 + Box 指针 + 标签，对齐后）",
        size_of::<List>()
    );
    println!(
        "    short 与 list 的 size_of_val 相同：{} / {}",
        std::mem::size_of_val(&short),
        std::mem::size_of_val(&list)
    );
    println!("    size_of::<Box<List>>() = {}", size_of::<Box<List>>());

    step(3, "表达式树：(1 + 2) * (10 / 4)");
    let e = Mul(
        Box::new(Add(Box::new(Num(1.0)), Box::new(Num(2.0)))),
        Box::new(Div(Box::new(Num(10.0)), Box::new(Num(4.0)))),
    );
    println!("    show = {}", show(&e));
    println!("    eval = {:?}", eval(&e));
    let bad = Div(
        Box::new(Num(1.0)),
        Box::new(Add(Box::new(Num(1.0)), Box::new(Num(-1.0)))),
    );
    println!("    show = {}", show(&bad));
    println!("    eval = {:?}（? 把 Err 一路往上传）", eval(&bad));

    step(4, "模式匹配穿过 Box：用 *box 或自动解引用");
    // 想匹配 Box 里面的值，得先解引用。这是 box 模式（unstable）缺席时的常用写法。
    if let Mul(left, _) = &e {
        match &**left {
            // left: &Box<Expr>；*left: Box<Expr>；**left: Expr；再取 & 才能不搬走
            Add(a, b) => println!("    左子树是加法：{} 与 {}", show(a), show(b)),
            other => println!("    左子树是别的：{}", show(other)),
        }
    }

    step(5, "100 万个节点的链：迭代 drop 保证不爆栈");
    const LEN: u32 = 1_000_000;
    let mut stack = Stack { head: None };
    for i in 0..LEN {
        let old = stack.head.take();
        stack.head = Some(Box::new(Node { val: i, next: old }));
    }
    println!("    建好了 {LEN} 个节点，现在让它离开作用域（走我们写的迭代 Drop）");
    drop(stack);
    println!("    安全释放完毕");

    println!("\n全部完成");
}
