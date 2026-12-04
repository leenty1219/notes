//! # c10_lifetime_own_or_borrow：什么时候别再和借用检查器较劲——clone / 所有权 / Rc / Cow / 索引
//!
//! 运行：`cargo run -p lab --bin c10_lifetime_own_or_borrow`
//!
//! 观察：同一个需求（解析配置后长期保存）的四种写法，以及“自引用结构体”的替代方案。
//!
//! ## 试着改改
//! 1. 写出注释里的 `SelfRef { slice: &text[..2], text }`：E0505（先借用 `text`，又把 `text` move 进结构体）。
//! 2. 把 `Arena` 的 `usize` 索引换成 `&'a Node`，再在持有引用时 `nodes.push(..)`：E0502。
//! 3. 把 `[步骤2]` 的输入改成全小写：`normalize` 返回 `Borrowed`，零分配。
//! 4. 写 `fn load() -> Borrowed<'_> { let s = String::new(); Borrowed { name: &s } }`：E0106；写成 `fn load(x: &str) -> Borrowed { let t = x.to_string(); Borrowed { name: &t } }`：E0515。改成返回 `Owned` 即可。
//!

use std::borrow::Cow;
use std::collections::HashMap;
use std::rc::Rc;

// ---------- 四种持有“名字”的写法 ----------
/// 1) 借用：零拷贝，但整个结构体被绑在源数据上。适合短命的“视图”（解析器、迭代器）。
struct Borrowed<'a> {
    name: &'a str,
}
/// 2) 拥有：最省心，可以随便存、随便返回、随便跨线程。
struct Owned {
    name: String,
}
/// 3) 共享所有权：多处持有同一份数据，clone 只加引用计数。
struct Shared {
    name: Rc<str>,
}
/// 4) Cow：大多数时候借用，需要修改时才克隆。
struct Maybe<'a> {
    name: Cow<'a, str>,
}

/// Cow 返回值：已经规范时零分配。
fn normalize(input: &str) -> Cow<'_, str> {
    if input.chars().any(|c| c.is_uppercase()) {
        Cow::Owned(input.to_lowercase()) // 需要改：分配
    } else {
        Cow::Borrowed(input) // 不需要改：零拷贝
    }
}

// ---------- 自引用结构体：写不出来的东西 ----------
/// 想让 `slice` 指向同一个结构体里的 `text`：
///
/// ```text
/// struct SelfRef<'a> { text: String, slice: &'a str }   // 'a 是谁的？没人能回答
/// let text = String::from("hello");
/// let s = SelfRef { slice: &text[..2], text };           // 先借用，又 move => 报错
/// ```
///
/// 替代方案 A：存范围（索引），需要时再切。
struct Doc {
    text: String,
    title: std::ops::Range<usize>,
}
impl Doc {
    fn new(text: &str) -> Self {
        let end = text.find('\n').unwrap_or(text.len());
        Doc {
            text: text.to_string(),
            title: 0..end,
        }
    }
    fn title(&self) -> &str {
        &self.text[self.title.clone()] // 每次现切：安全且结构体可以随意 move
    }
}

/// 替代方案 B：arena + 索引。图 / 树 / 带父指针的结构的通用解法。
#[derive(Debug)]
struct Node {
    label: String,
    parent: Option<usize>, // 不用 &Node：用下标
}
#[derive(Default, Debug)]
struct Arena {
    nodes: Vec<Node>,
}
impl Arena {
    fn add(&mut self, label: &str, parent: Option<usize>) -> usize {
        self.nodes.push(Node {
            label: label.into(),
            parent,
        });
        self.nodes.len() - 1
    }
    fn path(&self, mut id: usize) -> String {
        let mut parts = vec![self.nodes[id].label.as_str()];
        while let Some(p) = self.nodes[id].parent {
            parts.push(&self.nodes[p].label);
            id = p;
        }
        parts.reverse();
        parts.join("/")
    }
}

/// 替代方案 C：把拥有者与视图拆开；调用方同时持有两者。
#[allow(clippy::needless_lifetimes)] // 演示：显式写出 't
fn word_count<'t>(text: &'t str) -> HashMap<&'t str, usize> {
    let mut m = HashMap::new();
    for w in text.split_whitespace() {
        *m.entry(w).or_insert(0) += 1;
    }
    m
}

fn main() {
    println!("[步骤1] 四种持有方式");
    let src = String::from("Ferris");
    let b = Borrowed { name: &src };
    let o = Owned { name: src.clone() };
    let s = Shared {
        name: Rc::from(src.as_str()),
    };
    let s2 = Shared {
        name: Rc::clone(&s.name),
    };
    let m = Maybe {
        name: normalize(&src),
    };
    println!("  Borrowed = {} （受制于 src）", b.name);
    println!("  Owned    = {} （自由）", o.name);
    println!(
        "  Shared   = {} 强引用 {}",
        s.name,
        Rc::strong_count(&s2.name)
    );
    println!(
        "  Cow      = {}（是否借用：{}）",
        m.name,
        matches!(m.name, Cow::Borrowed(_))
    );

    println!("[步骤2] Cow：只在需要时才分配");
    for t in ["hello", "HeLLo"] {
        let r = normalize(t);
        let kind = if matches!(r, Cow::Borrowed(_)) {
            "借用(零分配)"
        } else {
            "拥有(已分配)"
        };
        println!("  {t:>5} -> {r:<5} {kind}");
    }

    println!("[步骤3] 自引用的替代 A：存索引范围");
    let doc = Doc::new("标题行\n正文第一段");
    let moved = doc; // 随便 move，不会失效
    println!("  title = {}", moved.title());

    println!("[步骤4] 替代 B：arena + 索引");
    let mut a = Arena::default();
    let root = a.add("root", None);
    let usr = a.add("usr", Some(root));
    let bin = a.add("bin", Some(usr));
    println!("  path(bin) = {}", a.path(bin));
    a.add("lib", Some(usr)); // 可以继续 push：没有任何借用挂在 a 上
    println!("  节点数 = {}", a.nodes.len());

    println!("[步骤5] 替代 C：拥有者与视图分开");
    let text = String::from("a b a c b a");
    let counts = word_count(&text);
    let mut v: Vec<_> = counts.into_iter().collect();
    v.sort();
    println!("  {v:?}");
}
