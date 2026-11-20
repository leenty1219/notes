//! # c15_tree_arena：用「Vec + 下标」(arena) 代替 `Rc<RefCell<Node>>` 表示树和图
//!
//! 运行：`cargo run -p lab --bin c15_tree_arena`
//!
//! ## 观察什么
//! - 所有节点放在一个 `Vec<Node>` 里，节点之间用 `NodeId(usize)` 互相引用：没有 `Rc`、没有 `RefCell`、没有 `Weak`、没有环泄漏。
//! - 父指针、子指针、兄弟指针都只是整数：想要「双向」随便存，不会有所有权问题。
//! - 修改只需要 `&mut Tree`，借用检查器在编译期就管住了，不会有运行时 `BorrowMutError`。
//! - 遍历：深度优先、广度优先、沿父指针回溯到根（路径）。
//! - 「删除」的两种做法：墓碑（`Option<Node>`）与代际下标（generation）防止悬空 ID。
//! - 同一个图（带环！）也能表示：环只是 ID 的循环，不涉及所有权，不会泄漏。
//!
//! ## 试着改改
//! 1. 在 `Tree::add_child` 里去掉 `&mut self`（改成 `&self`）→ 编译错误 E0596（不能通过 `&` 修改 Vec）。
//! 2. 给 `NodeId` 去掉 `Copy`，看看到处出现的 E0382（移动后使用），体会为什么 ID 类型几乎总是 `Copy`。
//! 3. 在步骤 5 里 `remove` 之后继续用旧的 `GenId` 访问，观察返回 `None` 而不是读到别人的数据。
//! 4. 想一想：如果要多线程访问这个 arena，只需要把整个 `Tree` 包进 `Mutex`（一把锁），而不是每个节点一把。

use std::collections::VecDeque;

fn step(n: u32, title: &str) {
    println!("\n── [{n}] {title} ──");
}

// ───────────────────────── 简单版 arena：只增不删 ─────────────────────────

/// 节点 ID。用 newtype 而不是裸 usize：类型系统帮你区分「这是节点 ID」而不是随便一个数字。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct NodeId(usize);

#[derive(Debug)]
struct Node {
    name: String,
    parent: Option<NodeId>,
    children: Vec<NodeId>,
}

#[derive(Default)]
struct Tree {
    nodes: Vec<Node>,
}

impl Tree {
    fn add_root(&mut self, name: &str) -> NodeId {
        self.push(name, None)
    }

    fn add_child(&mut self, parent: NodeId, name: &str) -> NodeId {
        let id = self.push(name, Some(parent));
        self.nodes[parent.0].children.push(id); // 只需要 &mut self，无 RefCell
        id
    }

    fn push(&mut self, name: &str, parent: Option<NodeId>) -> NodeId {
        let id = NodeId(self.nodes.len());
        self.nodes.push(Node {
            name: name.to_string(),
            parent,
            children: vec![],
        });
        id
    }

    fn get(&self, id: NodeId) -> &Node {
        &self.nodes[id.0]
    }

    /// 从某节点回溯到根的名字路径（用父指针，等价于 Rc 版里的 parent.upgrade()）
    fn path_to_root(&self, mut id: NodeId) -> Vec<&str> {
        let mut path = vec![self.get(id).name.as_str()];
        while let Some(p) = self.get(id).parent {
            path.push(self.get(p).name.as_str());
            id = p;
        }
        path
    }

    fn dfs(&self, id: NodeId, depth: usize, out: &mut Vec<String>) {
        out.push(format!("{}{}", "  ".repeat(depth), self.get(id).name));
        for &c in &self.get(id).children {
            self.dfs(c, depth + 1, out);
        }
    }

    fn bfs(&self, root: NodeId) -> Vec<&str> {
        let mut order = vec![];
        let mut queue = VecDeque::from([root]);
        while let Some(id) = queue.pop_front() {
            order.push(self.get(id).name.as_str());
            queue.extend(self.get(id).children.iter().copied());
        }
        order
    }
}

// ───────────────────────── 带代际的 arena：支持删除 ─────────────────────────

/// 代际 ID：下标 + 这个槽位被重用过几次。删除后旧 ID 的 generation 对不上，访问返回 None。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct GenId {
    index: usize,
    generation: u32,
}

struct Slot<T> {
    generation: u32,
    value: Option<T>,
}

struct GenArena<T> {
    slots: Vec<Slot<T>>,
    free: Vec<usize>,
}

impl<T> GenArena<T> {
    fn new() -> Self {
        GenArena {
            slots: vec![],
            free: vec![],
        }
    }

    fn insert(&mut self, value: T) -> GenId {
        if let Some(index) = self.free.pop() {
            let slot = &mut self.slots[index];
            slot.value = Some(value);
            GenId {
                index,
                generation: slot.generation,
            }
        } else {
            self.slots.push(Slot {
                generation: 0,
                value: Some(value),
            });
            GenId {
                index: self.slots.len() - 1,
                generation: 0,
            }
        }
    }

    fn get(&self, id: GenId) -> Option<&T> {
        let slot = self.slots.get(id.index)?;
        if slot.generation == id.generation {
            slot.value.as_ref()
        } else {
            None
        }
    }

    fn get_mut(&mut self, id: GenId) -> Option<&mut T> {
        let slot = self.slots.get_mut(id.index)?;
        if slot.generation == id.generation {
            slot.value.as_mut()
        } else {
            None
        }
    }

    fn remove(&mut self, id: GenId) -> Option<T> {
        let slot = self.slots.get_mut(id.index)?;
        if slot.generation != id.generation {
            return None;
        }
        let v = slot.value.take()?;
        slot.generation += 1; // 旧 ID 立刻失效
        self.free.push(id.index);
        Some(v)
    }
}

// ───────────────────────── 图：允许环 ─────────────────────────
struct Graph {
    names: Vec<&'static str>,
    edges: Vec<Vec<usize>>, // 邻接表：edges[i] 是 i 指向的节点下标
}

impl Graph {
    fn reachable_from(&self, start: usize) -> Vec<&'static str> {
        let mut seen = vec![false; self.names.len()];
        let mut stack = vec![start];
        let mut order = vec![];
        while let Some(i) = stack.pop() {
            if seen[i] {
                continue;
            }
            seen[i] = true;
            order.push(self.names[i]);
            // 逆序压栈，让输出按声明顺序访问
            stack.extend(self.edges[i].iter().rev().copied());
        }
        order
    }
}

fn main() {
    step(1, "构造一棵文件夹树");
    let mut tree = Tree::default();
    let root = tree.add_root("/");
    let usr = tree.add_child(root, "usr");
    let bin = tree.add_child(usr, "bin");
    let lib = tree.add_child(usr, "lib");
    let etc = tree.add_child(root, "etc");
    let _hosts = tree.add_child(etc, "hosts");
    println!(
        "    共 {} 个节点，全部在一个 Vec 里；ID 只是下标：root={:?} usr={:?} bin={:?}",
        tree.nodes.len(),
        root,
        usr,
        bin
    );
    println!(
        "    size_of::<NodeId>() = {}（一个 usize，Copy，随便复制）",
        std::mem::size_of::<NodeId>()
    );

    step(2, "深度优先打印 / 广度优先 / 回溯路径");
    let mut lines = vec![];
    tree.dfs(root, 0, &mut lines);
    for l in &lines {
        println!("    {l}");
    }
    println!("    BFS 顺序：{:?}", tree.bfs(root));
    println!("    lib 到根的路径：{:?}", tree.path_to_root(lib));

    step(3, "和 Rc<RefCell<Node>> 的对比");
    println!(
        "    Rc 版：children: RefCell<Vec<Rc<Node>>>，parent: RefCell<Weak<Node>>，要 upgrade、要防环、可能运行时 panic。"
    );
    println!(
        "    arena 版：children: Vec<NodeId>，parent: Option<NodeId>，一个 &mut Tree 搞定，编译期检查全部借用。"
    );
    println!(
        "    代价：ID 不会「自己」保活数据；节点要等整棵 Tree 被释放才一起回收（所以叫 arena）。"
    );

    step(4, "图里有环也没关系（环只是整数的循环，不是所有权环）");
    let g = Graph {
        names: vec!["A", "B", "C", "D"],
        edges: vec![vec![1, 2], vec![3], vec![3], vec![0]], // D → A 形成环
    };
    println!("    从 A 出发可达：{:?}", g.reachable_from(0));
    println!("    drop(g) 时一次性释放，没有泄漏，没有 Weak。");
    drop(g);

    step(5, "要删除节点？用代际 ID 防悬空");
    let mut arena: GenArena<String> = GenArena::new();
    let a = arena.insert("甲".to_string());
    let b = arena.insert("乙".to_string());
    println!("    a = {a:?}，b = {b:?}");
    if let Some(s) = arena.get_mut(a) {
        s.push_str("(改过)");
    }
    println!("    get(a) = {:?}", arena.get(a));
    println!("    remove(a) = {:?}", arena.remove(a));
    println!(
        "    再 get(a) = {:?}（旧 ID 失效，返回 None，而不是别人的数据）",
        arena.get(a)
    );
    let c = arena.insert("丙".to_string()); // 重用 a 的槽位，generation 变成 1
    println!("    c = {c:?}（同一个 index，generation 不同）");
    println!(
        "    用旧 a 访问 = {:?}，用 c 访问 = {:?}",
        arena.get(a),
        arena.get(c)
    );
    println!("    b 不受影响：{:?}", arena.get(b));
    println!("    这就是 slotmap / generational-arena / thunderdome 等 crate 的核心思路。");

    step(6, "社区工具一览");
    println!("    - id-arena / typed-arena / bumpalo：只增不删的 arena（后两者借出 &T 引用）");
    println!("    - slotmap / generational-arena / thunderdome：带代际的 arena，支持删除");
    println!("    - petgraph：成熟的图库（内部就是下标），不要自己重写图算法");
    println!("    - indextree / ego-tree：现成的树结构");

    println!("\n全部完成");
}
