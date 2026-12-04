//! # c15_ref_cycle_weak：引用循环会泄漏；`Weak<T>` 打破循环
//!
//! 运行：`cargo run -p lab --bin c15_ref_cycle_weak`
//!
//! ## 观察什么
//! - 步骤 1：官方的 `a ↔ b` 循环（`Rc<RefCell<List>>`）。每一步打印 strong_count，`a`、`b` 离开作用域后计数只减到 1。
//! - 步骤 2：带 `Drop` 探针的泄漏版本：离开作用域后**没有任何 drop 输出 = 内存泄漏**
//!   （Rust 的内存安全不保证「不泄漏」，`mem::forget` 与引用循环都是安全代码）。
//! - 步骤 3：同一个结构把反向指针换成 `Weak`，drop 正常发生。
//! - 步骤 4：官方的 `Node`（父 `Weak`，子 `Rc`）树：每个关键点打印 strong/weak 计数。
//! - 步骤 5：`Weak::upgrade()` 返回 `Option<Rc<T>>`：数据还在 → `Some`；强引用清零 → `None`。
//! - 步骤 6：`Rc::new_cyclic`、`Weak::new()`（不指向任何东西）、`ptr_eq`。
//! - 步骤 7：实际的父子双向树：删掉父节点，子节点的 `parent.upgrade()` 变为 `None`。
//!
//! ## 试着改改
//! 1. 在步骤 2 的作用域结束前加一行 `*x.next.borrow_mut() = None;` 打断环，看到两条 drop 输出出现。
//! 2. 把步骤 4 中 `Node::parent` 的 `Weak<Node>` 改成 `Rc<Node>`（并相应改构造代码）：形成环后 Node 不再 drop；
//!    再对 `leaf` 做 `{:?}` 打印会无限递归直到栈溢出，这是官方书上的警告。
//! 3. 在步骤 7 里先保留 `parent.upgrade()` 得到的 `Rc`，再 drop 原来的父节点，观察子节点还能不能升级成功。
//! 4. 把步骤 3 的 `Weak` 改成 `Rc`，确认它变回泄漏版本。

use std::cell::RefCell;
use std::rc::{Rc, Weak};

fn step(n: u32, title: &str) {
    println!("\n── [{n}] {title} ──");
}

// ───────────── 步骤 1：泄漏版（官方 Listing 15-25~15-26） ─────────────
use List::{Cons, Nil};

#[derive(Debug)]
#[allow(dead_code)] // 字段 0 只通过 Debug 被「读」，而 dead_code 分析会忽略 derive(Debug)
enum List {
    Cons(i32, RefCell<Rc<List>>), // 尾巴可以被替换 → 才能制造环
    Nil,
}

impl List {
    fn tail(&self) -> Option<&RefCell<Rc<List>>> {
        match self {
            Cons(_, item) => Some(item),
            Nil => None,
        }
    }
}

/// 带 Drop 的值，用来肉眼确认「到底有没有被释放」
struct Probe(&'static str);
impl Drop for Probe {
    fn drop(&mut self) {
        println!("      （drop）{} 被释放", self.0);
    }
}

// 步骤 1 的带探针版本：值里放一个 Probe
struct LeakNode {
    _probe: Probe,
    next: RefCell<Option<Rc<LeakNode>>>,
}

// 步骤 2 的修复版本：反向用 Weak
struct SafeNode {
    _probe: Probe,
    next: RefCell<Option<Rc<SafeNode>>>,
    prev: RefCell<Weak<SafeNode>>,
}

// ───────────── 步骤 3：官方的树 ─────────────
#[derive(Debug)]
struct Node {
    value: i32,
    parent: RefCell<Weak<Node>>,
    children: RefCell<Vec<Rc<Node>>>,
}

impl Drop for Node {
    fn drop(&mut self) {
        println!("      （drop）Node {} 被释放", self.value);
    }
}

fn main() {
    step(1, "官方的循环：a → b → a（泄漏）");
    {
        let a = Rc::new(Cons(5, RefCell::new(Rc::new(Nil))));
        println!("    a 创建后：a 强引用 = {}", Rc::strong_count(&a));
        println!("    a 的下一项 = {:?}", a.tail());

        let b = Rc::new(Cons(10, RefCell::new(Rc::clone(&a))));
        println!(
            "    b 创建后：a 强引用 = {}，b 强引用 = {}",
            Rc::strong_count(&a),
            Rc::strong_count(&b)
        );

        if let Some(link) = a.tail() {
            *link.borrow_mut() = Rc::clone(&b); // 让 a 指向 b：形成环
        }
        println!(
            "    环形成后：a 强引用 = {}，b 强引用 = {}",
            Rc::strong_count(&a),
            Rc::strong_count(&b)
        );
        // 取消下面一行的注释，会无限递归直到栈溢出：Debug 打印沿环走不到尽头
        // println!("a next item = {:?}", a.tail());
        println!("    现在 a、b 这两个变量要离开作用域了……");
    }
    println!(
        "    作用域结束。a 与 b 都只减了 1，计数仍是 1，数据从未释放（List 没有 Drop，看不到释放信息，下一步用带探针的版本证明）"
    );

    step(2, "带探针的泄漏版本：永远看不到 drop 输出");
    {
        let x = Rc::new(LeakNode {
            _probe: Probe("LeakNode x"),
            next: RefCell::new(None),
        });
        let y = Rc::new(LeakNode {
            _probe: Probe("LeakNode y"),
            next: RefCell::new(Some(Rc::clone(&x))),
        });
        *x.next.borrow_mut() = Some(Rc::clone(&y));
        println!(
            "    x 强引用 = {}，y 强引用 = {}",
            Rc::strong_count(&x),
            Rc::strong_count(&y)
        );
        println!("    离开作用域前（预期：之后没有任何 drop 输出）");
    }
    println!("    离开作用域后：没有 LeakNode 的 drop 输出。这就是泄漏。");

    step(3, "修复：反向指针用 Weak，drop 正常发生");
    {
        let x = Rc::new(SafeNode {
            _probe: Probe("SafeNode x"),
            next: RefCell::new(None),
            prev: RefCell::new(Weak::new()),
        });
        let y = Rc::new(SafeNode {
            _probe: Probe("SafeNode y"),
            next: RefCell::new(None),
            prev: RefCell::new(Rc::downgrade(&x)), // y.prev → x，弱引用
        });
        *x.next.borrow_mut() = Some(Rc::clone(&y)); // x.next → y，强引用
        println!(
            "    x：strong = {}, weak = {}",
            Rc::strong_count(&x),
            Rc::weak_count(&x)
        );
        println!(
            "    y：strong = {}, weak = {}",
            Rc::strong_count(&y),
            Rc::weak_count(&y)
        );
        println!("    y.prev 升级：{}", y.prev.borrow().upgrade().is_some());
        println!("    离开作用域，期待看到两个 drop：");
    }
    println!("    （上面出现了两条 drop 输出，没有泄漏）");

    step(4, "官方的树：leaf 与 branch 的 strong / weak 变化");
    let leaf = Rc::new(Node {
        value: 3,
        parent: RefCell::new(Weak::new()),
        children: RefCell::new(vec![]),
    });
    println!(
        "    leaf 的 parent = {:?}",
        leaf.parent.borrow().upgrade().map(|p| p.value)
    );
    println!(
        "    leaf：strong = {}，weak = {}",
        Rc::strong_count(&leaf),
        Rc::weak_count(&leaf)
    );
    {
        let branch = Rc::new(Node {
            value: 5,
            parent: RefCell::new(Weak::new()),
            children: RefCell::new(vec![Rc::clone(&leaf)]),
        });
        *leaf.parent.borrow_mut() = Rc::downgrade(&branch);
        println!("    branch 创建并连接后：");
        println!(
            "      branch：strong = {}，weak = {}",
            Rc::strong_count(&branch),
            Rc::weak_count(&branch)
        );
        println!(
            "      leaf：  strong = {}，weak = {}",
            Rc::strong_count(&leaf),
            Rc::weak_count(&leaf)
        );
        println!(
            "      leaf 的 parent = {:?}",
            leaf.parent.borrow().upgrade().map(|p| p.value)
        );
    } // branch 离开作用域：strong 变 0 → 释放（leaf 的 parent 是 Weak，不拦着）
    println!("    branch 离开作用域后：");
    println!(
        "      leaf 的 parent = {:?}（升级失败：父亲已经没了）",
        leaf.parent.borrow().upgrade().map(|p| p.value)
    );
    println!(
        "      leaf：strong = {}，weak = {}",
        Rc::strong_count(&leaf),
        Rc::weak_count(&leaf)
    );

    step(5, "upgrade() 的两种结果");
    let strong = Rc::new(Probe("被观察的值"));
    let weak = Rc::downgrade(&strong);
    println!(
        "    还有强引用时：upgrade().is_some() = {}",
        weak.upgrade().is_some()
    );
    println!(
        "    upgrade 会临时把 strong 加 1：持有升级结果时 strong = {}",
        {
            let tmp = weak.upgrade().unwrap();
            Rc::strong_count(&tmp)
        }
    );
    drop(strong);
    println!(
        "    强引用全没之后：upgrade().is_none() = {}",
        weak.upgrade().is_none()
    );
    println!(
        "    weak.strong_count() = {}，weak.weak_count() = {}",
        weak.strong_count(),
        weak.weak_count()
    );

    step(6, "Weak::new()、ptr_eq、Rc::new_cyclic");
    let empty: Weak<i32> = Weak::new(); // 不分配内存，永远 upgrade 失败
    println!("    Weak::new().upgrade() = {:?}", empty.upgrade());
    let r = Rc::new(1);
    let w1 = Rc::downgrade(&r);
    let w2 = Rc::downgrade(&r);
    println!("    两个 Weak 指向同一份：{}", Weak::ptr_eq(&w1, &w2));
    struct Gadget {
        me: Weak<Gadget>,
        id: u32,
    }
    let g = Rc::new_cyclic(|me| Gadget {
        me: me.clone(),
        id: 7,
    });
    println!(
        "    new_cyclic 造出自引用的 Gadget：id = {}，me 可升级 = {}",
        g.id,
        g.me.upgrade().is_some()
    );
    println!(
        "    g：strong = {}，weak = {}（自己的 Weak 不会阻止释放）",
        Rc::strong_count(&g),
        Rc::weak_count(&g)
    );

    step(7, "实战：双向树里删掉父节点之后");
    let child = Rc::new(Node {
        value: 2,
        parent: RefCell::new(Weak::new()),
        children: RefCell::new(vec![]),
    });
    let parent = Rc::new(Node {
        value: 1,
        parent: RefCell::new(Weak::new()),
        children: RefCell::new(vec![Rc::clone(&child)]),
    });
    *child.parent.borrow_mut() = Rc::downgrade(&parent);
    println!(
        "    child 的父亲 = {:?}",
        child.parent.borrow().upgrade().map(|p| p.value)
    );
    println!("    parent 有 {} 个孩子", parent.children.borrow().len());
    println!("    现在 drop(parent)：");
    drop(parent);
    println!(
        "    child 的父亲 = {:?}，child 仍然存活：strong = {}",
        child.parent.borrow().upgrade().map(|p| p.value),
        Rc::strong_count(&child)
    );

    println!("\n全部完成（main 结束时 leaf、child 才释放）");
}
