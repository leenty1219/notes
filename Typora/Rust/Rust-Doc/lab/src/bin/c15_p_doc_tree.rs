//! # c15_p_doc_tree：综合演示：一个迷你 DOM 树，把本章的智能指针全用上
//!
//! 运行：`cargo run -p lab --bin c15_p_doc_tree`
//!
//! ## 这个程序里谁负责什么
//! | 需求 | 用到的东西 | 在代码里的位置 |
//! |---|---|---|
//! | 父拥有子（树的所有权方向） | `Rc<Element>` 放进 `RefCell<Vec<..>>` | `Element::children` |
//! | 子要能找到父，但不能拥有父 | `Weak<Element>` | `Element::parent` |
//! | 多个元素共享同一份样式 | `Rc<Style>`（只读共享） | `Element::style` |
//! | 修改样式时不影响别人（写时克隆） | `Rc::make_mut` | `Element::restyle` |
//! | 元素创建后还能改子节点/属性（`&self`） | `RefCell`、`Cell` | `children`、`attrs`、`dirty` |
//! | 属性名：多数是静态字符串，少数是动态串 | `Cow<'static, str>` | `Element::set_attr` |
//! | 事件监听器：不同闭包放进同一个 Vec | `Box<dyn Fn(&str)>` | `Element::listeners` |
//! | 所有元素共享一个事件日志 | `Rc<RefCell<Vec<String>>>` | `Document::log` |
//! | 元素销毁时留下痕迹，确认没泄漏 | `impl Drop` + 线程局部存活计数 | `impl Drop for Element` |
//! | 「渲染中」标志，离开作用域自动恢复 | RAII 守卫 | `RenderGuard` |
//! | 全局默认样式，首次使用时才创建 | `LazyLock` | `DEFAULT_STYLE` |
//! | 事件冒泡时「先升级再递归」，不在持有借用时递归 | `Weak::upgrade` + 提前释放 `borrow()` | `Element::dispatch` |
//!
//! ## 观察什么
//! - 每一步之后「存活元素数」（由 `Drop` 维护）：确认删除子树后整棵子树被释放，没有泄漏。
//! - `Rc::strong_count` / `weak_count`：样式被几个元素共享；父节点被几个孩子弱引用。
//! - 把子树 `detach` 之后，父指针立刻失效（`upgrade` 返回 `None`），但子树本身还活着，直到最后一个持有者放手。
//!
//! ## 试着改改
//! 1. 把 `parent: RefCell<Weak<Element>>` 改成 `RefCell<Option<Rc<Element>>>`，运行后看「存活元素数」，步骤 7 之后永远不归零（引用循环泄漏）。
//! 2. 在 `main` 里写 `let p2 = Rc::clone(&p); p.on_event(move |_| p2.on_event(|_| {}));` 再 `p.dispatch("x")`：
//!    `dispatch` 正持有 `listeners.borrow()`，监听器里又 `borrow_mut()` 同一个 RefCell → 运行时 panic（编译器放行）。
//! 3. 给 `Style` 去掉 `Clone`：`Rc::make_mut` 要求 `T: Clone`，编译器会在 `.clone()` 与 `Rc::make_mut` 两处报错。
//! 4. 想想：如果要多线程渲染，要把哪些类型换掉？（`Rc→Arc`，`RefCell→Mutex/RwLock`，`Cell→Atomic*`，`Box<dyn Fn>` 加 `+ Send + Sync`。）

use std::borrow::Cow;
use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};
use std::sync::LazyLock;

fn step(n: u32, title: &str) {
    println!("\n── [{n}] {title} ──");
}

// ───────────────────────── 存活计数 ─────────────────────────
thread_local! {
    static ALIVE: Cell<usize> = const { Cell::new(0) };
}
fn alive() -> usize {
    ALIVE.with(|a| a.get())
}

// ───────────────────────── 样式（共享、只读、需要时克隆） ─────────────────────────
#[derive(Debug, Clone, PartialEq)]
struct Style {
    color: &'static str,
    bold: bool,
}

/// 全局默认样式：第一次有人用时才创建
static DEFAULT_STYLE: LazyLock<Style> = LazyLock::new(|| Style {
    color: "black",
    bold: false,
});

// ───────────────────────── 元素 ─────────────────────────
type Listener = Box<dyn Fn(&str)>;

struct Element {
    tag: &'static str,
    attrs: RefCell<Vec<(&'static str, Cow<'static, str>)>>,
    style: RefCell<Rc<Style>>,
    parent: RefCell<Weak<Element>>,
    children: RefCell<Vec<Rc<Element>>>,
    listeners: RefCell<Vec<Listener>>,
    log: Rc<RefCell<Vec<String>>>,
    dirty: Cell<bool>,
}

impl Element {
    fn new(tag: &'static str, style: Rc<Style>, log: &Rc<RefCell<Vec<String>>>) -> Rc<Element> {
        ALIVE.with(|a| a.set(a.get() + 1));
        Rc::new(Element {
            tag,
            attrs: RefCell::new(vec![]),
            style: RefCell::new(style),
            parent: RefCell::new(Weak::new()),
            children: RefCell::new(vec![]),
            listeners: RefCell::new(vec![]),
            log: Rc::clone(log),
            dirty: Cell::new(false),
        })
    }

    /// 只有 &self：靠 RefCell 修改 children；靠 Weak 设置父指针
    fn append(self: &Rc<Self>, child: &Rc<Element>) {
        *child.parent.borrow_mut() = Rc::downgrade(self);
        self.children.borrow_mut().push(Rc::clone(child));
        self.dirty.set(true);
        self.log
            .borrow_mut()
            .push(format!("append {} -> {}", child.tag, self.tag));
    }

    /// 从父节点摘下来：父指针清空，并从父亲的 children 里移除
    fn detach(self: &Rc<Self>) {
        if let Some(p) = self.parent.borrow().upgrade() {
            p.children.borrow_mut().retain(|c| !Rc::ptr_eq(c, self));
            p.dirty.set(true);
        }
        *self.parent.borrow_mut() = Weak::new();
        self.log.borrow_mut().push(format!("detach {}", self.tag));
    }

    /// 属性名多半是静态字面量，值可能是字面量也可能是运行时拼出来的：Cow 都能装
    fn set_attr(&self, name: &'static str, value: impl Into<Cow<'static, str>>) {
        let value = value.into();
        let mut attrs = self.attrs.borrow_mut();
        if let Some(slot) = attrs.iter_mut().find(|(k, _)| *k == name) {
            slot.1 = value;
        } else {
            attrs.push((name, value));
        }
    }

    /// 写时克隆：样式被别人共享时，改这里不会影响别的元素
    fn restyle(&self, f: impl FnOnce(&mut Style)) {
        let mut slot = self.style.borrow_mut();
        f(Rc::make_mut(&mut slot)); // 如果有人共享，make_mut 先克隆一份
    }

    fn on_event(&self, f: impl Fn(&str) + 'static) {
        self.listeners.borrow_mut().push(Box::new(f));
    }

    /// 事件冒泡：先自己的监听器，再沿 Weak 父指针往上
    fn dispatch(self: &Rc<Self>, event: &str) {
        for l in self.listeners.borrow().iter() {
            l(event);
        }
        let parent = self.parent.borrow().upgrade(); // 先升级再用，不在持有借用时递归
        if let Some(p) = parent {
            p.dispatch(event);
        }
    }

    fn path(self: &Rc<Self>) -> String {
        match self.parent.borrow().upgrade() {
            Some(p) => format!("{}/{}", p.path(), self.tag),
            None => self.tag.to_string(),
        }
    }

    fn render(&self, depth: usize, out: &mut String) {
        let _g = RenderGuard::enter(); // 守卫：渲染深度 +1，离开自动 -1
        let attrs: String = self
            .attrs
            .borrow()
            .iter()
            .map(|(k, v)| format!(" {k}=\"{v}\""))
            .collect();
        let st = self.style.borrow();
        let style = format!(" [{}{}]", st.color, if st.bold { ",bold" } else { "" });
        out.push_str(&format!(
            "{}<{}{}>{}\n",
            "  ".repeat(depth),
            self.tag,
            attrs,
            style
        ));
        for c in self.children.borrow().iter() {
            c.render(depth + 1, out);
        }
        self.dirty.set(false);
    }
}

impl Drop for Element {
    fn drop(&mut self) {
        ALIVE.with(|a| a.set(a.get() - 1));
        self.log.borrow_mut().push(format!("drop {}", self.tag));
    }
}

// ───────────────────────── RAII 守卫 ─────────────────────────
thread_local! {
    static RENDER_DEPTH: Cell<usize> = const { Cell::new(0) };
    static MAX_DEPTH: Cell<usize> = const { Cell::new(0) };
}
struct RenderGuard;
impl RenderGuard {
    fn enter() -> RenderGuard {
        RENDER_DEPTH.with(|d| {
            d.set(d.get() + 1);
            MAX_DEPTH.with(|m| m.set(m.get().max(d.get())));
        });
        RenderGuard
    }
}
impl Drop for RenderGuard {
    fn drop(&mut self) {
        RENDER_DEPTH.with(|d| d.set(d.get() - 1));
    }
}

fn main() {
    let log: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(vec![]));
    let shared_style = Rc::new((*DEFAULT_STYLE).clone());

    step(1, "创建元素：多个元素共享同一份样式");
    let html = Element::new("html", Rc::clone(&shared_style), &log);
    let body = Element::new("body", Rc::clone(&shared_style), &log);
    let h1 = Element::new("h1", Rc::clone(&shared_style), &log);
    let p = Element::new("p", Rc::clone(&shared_style), &log);
    println!("    存活元素数 = {}", alive());
    println!(
        "    shared_style 强引用 = {}（变量本身 + 4 个元素）",
        Rc::strong_count(&shared_style)
    );

    step(2, "搭树：父持有子（Rc），子指向父（Weak）");
    html.append(&body);
    body.append(&h1);
    body.append(&p);
    println!(
        "    body：strong = {}（变量 + html.children），weak = {}（h1 与 p 的父指针）",
        Rc::strong_count(&body),
        Rc::weak_count(&body)
    );
    println!("    p 的路径 = {}", p.path());

    step(3, "属性：Cow 同时装静态与动态字符串");
    h1.set_attr("class", "title"); // 字面量 → Borrowed
    p.set_attr("id", format!("para-{}", 1)); // 动态 String → Owned
    p.set_attr("class", "intro");
    p.set_attr("class", "intro big"); // 覆盖
    let mut out = String::new();
    html.render(0, &mut out);
    print!("{out}");
    println!(
        "    渲染期间最大嵌套深度（守卫计数）= {}，渲染后深度 = {}",
        MAX_DEPTH.with(|m| m.get()),
        RENDER_DEPTH.with(|d| d.get())
    );

    step(4, "写时克隆：改 h1 的样式，不影响别人");
    h1.restyle(|s| {
        s.bold = true;
        s.color = "red";
    });
    println!(
        "    shared_style 强引用 = {}（h1 已经分家了，少了一个）",
        Rc::strong_count(&shared_style)
    );
    let mut out = String::new();
    html.render(0, &mut out);
    print!("{out}");

    step(5, "事件冒泡：Box<dyn Fn> + 共享日志");
    let clicks = Rc::new(Cell::new(0u32));
    let c2 = Rc::clone(&clicks);
    body.on_event(move |e| {
        c2.set(c2.get() + 1);
        println!("      body 收到 {e}");
    });
    html.on_event(|e| println!("      html 收到 {e}"));
    p.on_event(|e| println!("      p 收到 {e}"));
    println!("    在 p 上触发 click：");
    p.dispatch("click");
    println!("    body 监听器累计被调用 {} 次", clicks.get());

    step(6, "detach：摘下子树，父指针立刻失效，但子树还活着");
    println!("    摘之前 p 的路径 = {}", p.path());
    p.detach();
    println!("    摘之后 p 的路径 = {}（没有父亲了）", p.path());
    println!(
        "    body 现在有 {} 个孩子，p 仍然存活：strong = {}",
        body.children.borrow().len(),
        Rc::strong_count(&p)
    );
    println!("    存活元素数 = {}（没有元素被释放）", alive());

    step(7, "释放：最后一个持有者放手，整棵子树随之释放");
    drop(p);
    println!("    drop(p) 之后存活 = {}（p 是最后一个持有者）", alive());
    drop(h1);
    println!(
        "    drop(h1) 之后存活 = {}（html→body→h1 的链上仍然持有）",
        alive()
    );
    drop(body);
    println!("    drop(body) 之后存活 = {}（html 还握着 body）", alive());
    drop(html);
    println!(
        "    drop(html) 之后存活 = {}（整棵树释放，没有泄漏）",
        alive()
    );
    println!("    事件日志（共 {} 条）：", log.borrow().len());
    for (i, l) in log.borrow().iter().enumerate() {
        println!("      {i:>2}. {l}");
    }

    step(8, "深一点的树：100 层嵌套，一路递归 drop 没问题");
    let root = Element::new("n0", Rc::clone(&shared_style), &log);
    let mut cur = Rc::clone(&root);
    for _ in 1..100 {
        let child = Element::new("n", Rc::clone(&shared_style), &log);
        cur.append(&child);
        cur = child;
    }
    println!("    建好 100 个元素，存活 = {}", alive());
    drop(cur);
    drop(root);
    println!("    全部放手后存活 = {}", alive());
    println!("    （递归 drop 在上万层时会栈溢出，那时参考 c15_linked_list 的迭代式 Drop）");

    println!("\n全部完成");
}
