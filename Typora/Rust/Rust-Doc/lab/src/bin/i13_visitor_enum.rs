//! 用 enum 建模一棵表达式树: 求值、打印、化简、访问者 (visitor)，以及"封闭集 vs 开放集"。
//!
//! 运行: `cargo run -p lab --bin i13_visitor_enum`
//!
//! 观察输出:
//! - `== 1 ==`: `enum Expr` + `match` 写的求值器 / 打印器 (`impl Display`)。
//! - `== 2 ==`: 新增"操作"(求值、统计节点数、收集变量) 只需再写一个函数，不改 enum。
//! - `== 3 ==`: 传统访问者 trait (`Visitor`) 与 `walk` 函数: 当遍历逻辑要复用时才值得。
//! - `== 4 ==`: 常量折叠 (fold) 返回新树: 消费 `Box<Expr>` 再重建。
//! - `== 5 ==`: 开放集: 用 `trait Shape` + `Vec<Box<dyn Shape>>`，新增类型不改旧代码，
//!   但新增操作要改 trait。这就是表达式问题 (expression problem)。
//! - `== 6 ==`: 大 enum 变体: `size_of` 对比，`Box` 后 enum 变小。
//! - `== 7 ==`: `Option<Box<T>>` 递归类型: 手写二叉搜索树。
//!
//! 试着改改:
//! 1. 在 `enum Expr` 里新增变体 `Div(Box<Expr>, Box<Expr>)`，不改别处:
//!    每个 `match` 都 E0004 `non-exhaustive patterns`。这是 enum 的"好处": 编译器逐个指出要改的地方。
//!    如果某个 `match` 用了 `_ =>`，它会**悄悄**吞掉新变体，这是通配分支的代价。
//! 2. 把 `Neg(Box<Expr>)` 改成 `Neg(Expr)`: E0072 `recursive type `Expr` has infinite size`，
//!    编译器会建议 `Box`。
//! 3. 删掉 `impl Shape for Square` 的 `area`: E0046。新增一个 `struct Hexagon; impl Shape for Hexagon`:
//!    不改任何旧代码即可放进 `Vec<Box<dyn Shape>>`，这是 trait 对象的"开放"。
//! 4. 给 `Visitor` trait 增加一个泛型方法 `fn generic<T>(&mut self, _t: T) {}`:
//!    `walk(.., v: &mut dyn Visitor)` 报 E0038 `the trait `Visitor` is not dyn compatible`。
//!    解法: 给方法加 `where Self: Sized`，或把 `walk` 改成泛型 `V: Visitor`。

use std::collections::BTreeSet;
use std::fmt;
use std::mem::size_of;

// ---------------------------------------------------------------------------
// 1. 表达式 enum
// ---------------------------------------------------------------------------

/// 递归 enum 必须用 `Box` 打破无限大小。
#[derive(Debug, Clone, PartialEq)]
enum Expr {
    Num(f64),
    Var(String),
    Neg(Box<Expr>),
    Add(Box<Expr>, Box<Expr>),
    Mul(Box<Expr>, Box<Expr>),
}

// 构造函数: 让 `add(num(1.0), var("x"))` 比 `Expr::Add(Box::new(..), Box::new(..))` 好读。
fn num(n: f64) -> Expr {
    Expr::Num(n)
}
fn var(name: &str) -> Expr {
    Expr::Var(name.to_string())
}
fn neg(e: Expr) -> Expr {
    Expr::Neg(Box::new(e))
}
fn add(a: Expr, b: Expr) -> Expr {
    Expr::Add(Box::new(a), Box::new(b))
}
fn mul(a: Expr, b: Expr) -> Expr {
    Expr::Mul(Box::new(a), Box::new(b))
}

/// 求值错误也是 enum。
#[derive(Debug, PartialEq)]
enum EvalError {
    Unbound(String),
}

impl fmt::Display for EvalError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EvalError::Unbound(name) => write!(f, "unbound variable `{name}`"),
        }
    }
}

impl std::error::Error for EvalError {}

fn eval(e: &Expr, env: &[(&str, f64)]) -> Result<f64, EvalError> {
    Ok(match e {
        Expr::Num(n) => *n,
        Expr::Var(name) => env
            .iter()
            .find(|(k, _)| k == name)
            .map(|&(_, v)| v)
            .ok_or_else(|| EvalError::Unbound(name.clone()))?,
        Expr::Neg(inner) => -eval(inner, env)?,
        Expr::Add(a, b) => eval(a, env)? + eval(b, env)?,
        Expr::Mul(a, b) => eval(a, env)? * eval(b, env)?,
    })
}

/// 带优先级的打印: 只在需要时加括号。
impl fmt::Display for Expr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fn prec(e: &Expr) -> u8 {
            match e {
                Expr::Add(..) => 1,
                Expr::Mul(..) => 2,
                Expr::Neg(..) => 3,
                Expr::Num(_) | Expr::Var(_) => 4,
            }
        }
        fn child(f: &mut fmt::Formatter<'_>, e: &Expr, parent: u8) -> fmt::Result {
            if prec(e) < parent {
                write!(f, "({e})")
            } else {
                write!(f, "{e}")
            }
        }
        match self {
            Expr::Num(n) => write!(f, "{n}"),
            Expr::Var(v) => write!(f, "{v}"),
            Expr::Neg(e) => {
                write!(f, "-")?;
                child(f, e, 3)
            }
            Expr::Add(a, b) => {
                child(f, a, 1)?;
                write!(f, " + ")?;
                child(f, b, 1)
            }
            Expr::Mul(a, b) => {
                child(f, a, 2)?;
                write!(f, " * ")?;
                child(f, b, 3) // 右结合边界取更高，保证 a * (b * c) 保留括号
            }
        }
    }
}

fn section_basic(tree: &Expr) {
    println!("== 1. enum + match: 求值与打印 ==");
    println!("  tree = {tree}");
    println!("  Debug 片段 = {:?}", add(num(1.0), var("x")));
    println!("  x=2, y=5 => {:?}", eval(tree, &[("x", 2.0), ("y", 5.0)]));
    println!("  只给 x   => {:?}", eval(tree, &[("x", 2.0)]));
    match eval(tree, &[]) {
        Ok(v) => println!("  得到 {v}"),
        Err(e) => println!("  错误信息(Display): {e}"),
    }
}

// ---------------------------------------------------------------------------
// 2. 新增"操作"= 新函数，不碰 enum
// ---------------------------------------------------------------------------

fn count_nodes(e: &Expr) -> usize {
    1 + match e {
        Expr::Num(_) | Expr::Var(_) => 0,
        Expr::Neg(a) => count_nodes(a),
        Expr::Add(a, b) | Expr::Mul(a, b) => count_nodes(a) + count_nodes(b),
    }
}

fn depth(e: &Expr) -> usize {
    1 + match e {
        Expr::Num(_) | Expr::Var(_) => 0,
        Expr::Neg(a) => depth(a),
        Expr::Add(a, b) | Expr::Mul(a, b) => depth(a).max(depth(b)),
    }
}

fn section_new_operations(tree: &Expr) {
    println!("\n== 2. 新增操作 = 新函数 ==");
    println!(
        "  count_nodes = {}, depth = {}",
        count_nodes(tree),
        depth(tree)
    );
}

// ---------------------------------------------------------------------------
// 3. 访问者 trait: 把"怎么遍历"和"遍历时做什么"分开
// ---------------------------------------------------------------------------

trait Visitor {
    fn visit_num(&mut self, _n: f64) {}
    fn visit_var(&mut self, _name: &str) {}
    /// 访问任何节点之前调用，默认什么也不做。
    fn enter(&mut self, _e: &Expr) {}
}

/// 遍历逻辑只写一份。`&mut dyn Visitor` 让 `Visitor` 保持 dyn 兼容。
fn walk(e: &Expr, v: &mut dyn Visitor) {
    v.enter(e);
    match e {
        Expr::Num(n) => v.visit_num(*n),
        Expr::Var(name) => v.visit_var(name),
        Expr::Neg(a) => walk(a, v),
        Expr::Add(a, b) | Expr::Mul(a, b) => {
            walk(a, v);
            walk(b, v);
        }
    }
}

#[derive(Default)]
struct VarCollector(BTreeSet<String>);

impl Visitor for VarCollector {
    fn visit_var(&mut self, name: &str) {
        self.0.insert(name.to_string());
    }
}

#[derive(Default)]
struct Stats {
    nums: usize,
    sum: f64,
    nodes: usize,
}

impl Visitor for Stats {
    fn visit_num(&mut self, n: f64) {
        self.nums += 1;
        self.sum += n;
    }
    fn enter(&mut self, _: &Expr) {
        self.nodes += 1;
    }
}

fn section_visitor(tree: &Expr) {
    println!("\n== 3. Visitor + walk ==");
    let mut vars = VarCollector::default();
    walk(tree, &mut vars);
    println!("  变量集合 = {:?}", vars.0);
    let mut st = Stats::default();
    walk(tree, &mut st);
    println!(
        "  常量个数={} 常量之和={} 节点数={}",
        st.nums, st.sum, st.nodes
    );
}

// ---------------------------------------------------------------------------
// 4. 化简 (常量折叠): 消费旧树，产出新树
// ---------------------------------------------------------------------------

fn simplify(e: Expr) -> Expr {
    match e {
        Expr::Add(a, b) => match (simplify(*a), simplify(*b)) {
            (Expr::Num(x), Expr::Num(y)) => Expr::Num(x + y),
            (Expr::Num(z), other) | (other, Expr::Num(z)) if z == 0.0 => other,
            (a, b) => add(a, b),
        },
        Expr::Mul(a, b) => match (simplify(*a), simplify(*b)) {
            (Expr::Num(x), Expr::Num(y)) => Expr::Num(x * y),
            (Expr::Num(z), _) | (_, Expr::Num(z)) if z == 0.0 => Expr::Num(0.0),
            (Expr::Num(o), other) | (other, Expr::Num(o)) if o == 1.0 => other,
            (a, b) => mul(a, b),
        },
        Expr::Neg(a) => match simplify(*a) {
            Expr::Num(x) => Expr::Num(-x),
            Expr::Neg(inner) => *inner, // --x => x
            other => neg(other),
        },
        leaf @ (Expr::Num(_) | Expr::Var(_)) => leaf,
    }
}

fn section_simplify() {
    println!("\n== 4. 化简: 消费 Box<Expr> 再重建 ==");
    let e = add(mul(num(1.0), var("x")), add(num(2.0), num(3.0)));
    println!("  化简前: {e}");
    println!("  化简后: {}", simplify(e));
    let e = neg(neg(mul(num(0.0), var("y"))));
    println!("  化简前: {e}");
    println!("  化简后: {}", simplify(e));
}

// ---------------------------------------------------------------------------
// 5. 开放集: trait 对象
// ---------------------------------------------------------------------------

trait Shape {
    fn area(&self) -> f64;
    fn name(&self) -> String;
}

struct Square(f64);
struct Circle(f64);

impl Shape for Square {
    fn area(&self) -> f64 {
        self.0 * self.0
    }
    fn name(&self) -> String {
        "square".into()
    }
}
impl Shape for Circle {
    fn area(&self) -> f64 {
        std::f64::consts::PI * self.0 * self.0
    }
    fn name(&self) -> String {
        "circle".into()
    }
}

fn section_open_set() {
    println!("\n== 5. 开放集 (trait 对象): 加类型容易，加操作难 ==");
    // 另一个 crate 也能 impl Shape 并放进这个 Vec
    let shapes: Vec<Box<dyn Shape>> = vec![Box::new(Square(2.0)), Box::new(Circle(1.0))];
    for s in &shapes {
        println!("  {:<7} area = {:.3}", s.name(), s.area());
    }
    println!(
        "  总面积 = {:.3}",
        shapes.iter().map(|s| s.area()).sum::<f64>()
    );
}

// ---------------------------------------------------------------------------
// 6. 大变体 enum
// ---------------------------------------------------------------------------

// 故意的反面教材: 去掉下面的 allow 会得到 clippy::large_enum_variant 警告
// (`large size difference between variants`)，修法就是 `Slim` 里的 Box。
#[allow(dead_code, clippy::large_enum_variant)]
enum Fat {
    Small(u8),
    Big([u8; 1024]),
}

#[allow(dead_code)]
enum Slim {
    Small(u8),
    Big(Box<[u8; 1024]>),
}

fn section_sizes() {
    println!("\n== 6. enum 的大小 = 最大变体 + tag ==");
    println!("  size_of::<Fat>()  = {}", size_of::<Fat>());
    println!("  size_of::<Slim>() = {}", size_of::<Slim>());
    println!(
        "  size_of::<Expr>() = {} (最大的负载是 String=24 字节，tag 藏进了 String 容量字段的 niche，所以没有变大)",
        size_of::<Expr>()
    );
    println!(
        "  size_of::<Option<Box<Expr>>>() = {} (空指针优化: 没有额外 tag)",
        size_of::<Option<Box<Expr>>>()
    );
    println!(
        "  size_of::<Option<f64>>() = {} (没有 niche，需要 tag)",
        size_of::<Option<f64>>()
    );
}

// ---------------------------------------------------------------------------
// 7. Option<Box<T>> 递归类型: 二叉搜索树
// ---------------------------------------------------------------------------

#[derive(Debug, Default)]
struct Bst {
    root: Option<Box<Node>>,
}

#[derive(Debug)]
struct Node {
    key: i32,
    left: Option<Box<Node>>,
    right: Option<Box<Node>>,
}

impl Bst {
    fn insert(&mut self, key: i32) -> bool {
        // 用 &mut Option<Box<Node>> 游标下降，避免递归和 clone
        let mut cur = &mut self.root;
        while let Some(node) = cur {
            if key == node.key {
                return false;
            }
            cur = if key < node.key {
                &mut node.left
            } else {
                &mut node.right
            };
        }
        *cur = Some(Box::new(Node {
            key,
            left: None,
            right: None,
        }));
        true
    }

    fn in_order(&self) -> Vec<i32> {
        fn go(n: &Option<Box<Node>>, out: &mut Vec<i32>) {
            if let Some(node) = n {
                go(&node.left, out);
                out.push(node.key);
                go(&node.right, out);
            }
        }
        let mut out = Vec::new();
        go(&self.root, &mut out);
        out
    }

    fn height(&self) -> usize {
        fn go(n: &Option<Box<Node>>) -> usize {
            n.as_ref()
                .map_or(0, |node| 1 + go(&node.left).max(go(&node.right)))
        }
        go(&self.root)
    }
}

fn section_bst() {
    println!("\n== 7. Option<Box<T>>: 二叉搜索树 ==");
    let mut t = Bst::default();
    for k in [5, 2, 8, 1, 9, 3, 5] {
        let fresh = t.insert(k);
        print!("{k}{} ", if fresh { "" } else { "(重复)" });
    }
    println!();
    println!("  中序 = {:?}, 高度 = {}", t.in_order(), t.height());
}

fn main() {
    // (x + 2) * -(y + 3) + 4
    let tree = add(
        mul(add(var("x"), num(2.0)), neg(add(var("y"), num(3.0)))),
        num(4.0),
    );
    section_basic(&tree);
    section_new_operations(&tree);
    section_visitor(&tree);
    section_simplify();
    section_open_set();
    section_sizes();
    section_bst();
}
