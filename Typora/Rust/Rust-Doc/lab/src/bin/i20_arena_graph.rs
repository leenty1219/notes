//! 用索引代替指针: arena 图、generational index (代际索引)、`swap_remove` 陷阱、ECS 入门。
//!
//! 运行: `cargo run -p lab --bin i20_arena_graph`
//!
//! 观察输出:
//! - `== 1 ==` `Vec<Node>` + `NodeId` 新类型表示一个**有环**图，BFS 求最短路、DFS 检测环。
//!   没有 `Rc`、`RefCell`、`Weak`、生命周期，借用检查器完全不碍事。
//! - `== 2 ==` 朴素索引的陷阱: `swap_remove` 把最后一个元素挪到洞里，原来指向它的索引悬空/串号。
//! - `== 3 ==` 手写 generational arena: 删除后槽位复用，但旧句柄因代数不匹配而失效 (ABA 问题的解法)。
//! - `== 4 ==` ECS 入门: 实体 = 整数 id，组件 = 并行的 `Vec<Option<_>>`，系统 = 遍历这些 Vec 的函数。
//!
//! 试着改改:
//! 1. 在 `section_swap_remove_trap` 里把 `swap_remove(0)` 换成 `remove(0)`: 其余元素整体前移 (O(n))，
//!    所有索引都错位。用 `Option<T>` 槽位 (墓碑) 或 generational arena 才能保持索引稳定。
//! 2. 在 `Arena::get` 里把 `Slot::Occupied { generation, value } if *generation == h.generation => Some(value),`
//!    换成 `Slot::Occupied { value, .. } => Some(value),` (去掉代数比较):
//!    输出里 `stale handle get(alice)` 从 `None` 变成 `Some("carol")` —— 旧句柄读到了新对象 (ABA 串号)。
//! 3. 在 `section_graph` 里把 `g.add_edge(d, e)` 换成 `g.add_edge(d, 3)`:
//!    E0308 mismatched types: expected `NodeId`, found integer。新类型阻止了"把普通整数当节点 id"。
//! 4. 把 `g.add_edge(d, e)` 换成 `g.add_edge(NodeId(99), e)`:
//!    运行时 panic `index out of bounds: the len is 5 but the index is 99`。
//!    朴素索引的越界是可检查的 panic，不是 UB; 想要 `None` 就用 `Vec::get`。

use std::collections::VecDeque;

// ---------------------------------------------------------------------------
// 1. Arena 图
// ---------------------------------------------------------------------------

/// 新类型: 防止把"节点 id"和"边 id"、普通整数混用。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct NodeId(u32);

struct Node {
    name: &'static str,
    out: Vec<NodeId>,
}

#[derive(Default)]
struct Graph {
    nodes: Vec<Node>,
}

impl Graph {
    fn add_node(&mut self, name: &'static str) -> NodeId {
        let id = NodeId(self.nodes.len() as u32);
        self.nodes.push(Node {
            name,
            out: Vec::new(),
        });
        id
    }

    fn add_edge(&mut self, from: NodeId, to: NodeId) {
        self.nodes[from.0 as usize].out.push(to);
    }

    fn node(&self, id: NodeId) -> &Node {
        &self.nodes[id.0 as usize]
    }

    /// BFS 最短路: 返回节点名序列。
    fn shortest_path(&self, from: NodeId, to: NodeId) -> Option<Vec<&'static str>> {
        let mut prev: Vec<Option<NodeId>> = vec![None; self.nodes.len()];
        let mut seen = vec![false; self.nodes.len()];
        let mut queue = VecDeque::from([from]);
        seen[from.0 as usize] = true;
        while let Some(cur) = queue.pop_front() {
            if cur == to {
                // 沿 prev 回溯
                let mut path = vec![self.node(cur).name];
                let mut at = cur;
                while let Some(p) = prev[at.0 as usize] {
                    path.push(self.node(p).name);
                    at = p;
                }
                path.reverse();
                return Some(path);
            }
            for &next in &self.node(cur).out {
                if !seen[next.0 as usize] {
                    seen[next.0 as usize] = true;
                    prev[next.0 as usize] = Some(cur);
                    queue.push_back(next);
                }
            }
        }
        None
    }

    /// DFS 三色法检测环。
    fn has_cycle(&self) -> bool {
        #[derive(Clone, Copy, PartialEq)]
        enum Color {
            White,
            Gray,
            Black,
        }
        fn visit(g: &Graph, id: NodeId, color: &mut [Color]) -> bool {
            color[id.0 as usize] = Color::Gray;
            for &next in &g.node(id).out {
                // 先把颜色拷出来再 match: 守卫 (`if`) 里不能再可变借用 color (E0510)
                let c = color[next.0 as usize];
                match c {
                    Color::Gray => return true,
                    Color::White if visit(g, next, color) => return true,
                    _ => {}
                }
            }
            color[id.0 as usize] = Color::Black;
            false
        }
        let mut color = vec![Color::White; self.nodes.len()];
        (0..self.nodes.len() as u32)
            .any(|i| color[i as usize] == Color::White && visit(self, NodeId(i), &mut color))
    }
}

fn section_graph() {
    println!("== 1. Vec<Node> + NodeId: 有环图毫无压力 ==");
    let mut g = Graph::default();
    let a = g.add_node("A");
    let b = g.add_node("B");
    let c = g.add_node("C");
    let d = g.add_node("D");
    let e = g.add_node("E");
    g.add_edge(a, b);
    g.add_edge(a, c);
    g.add_edge(b, d);
    g.add_edge(c, d);
    g.add_edge(d, e);
    println!("  A -> E 最短路: {:?}", g.shortest_path(a, e));
    println!("  E -> A 最短路: {:?}", g.shortest_path(e, a));
    println!("  有环? {}", g.has_cycle());
    g.add_edge(e, a); // 回边 => 环。如果用 Rc<RefCell<Node>> 这里就是内存泄漏
    println!("  加回边 E -> A 之后有环? {}", g.has_cycle());
    println!("  E -> A 最短路: {:?}", g.shortest_path(e, a));
    // 整个图是一个 Vec: 一次 drop 全部释放，缓存友好
}

// ---------------------------------------------------------------------------
// 2. swap_remove 陷阱
// ---------------------------------------------------------------------------

fn section_swap_remove_trap() {
    println!("\n== 2. swap_remove: 索引稳定性陷阱 ==");
    let mut items = vec!["a", "b", "c", "d"];
    // 外部保存的"指针": 想引用 "d" (下标 3)
    let handle_to_d = 3usize;
    println!("  handle_to_d 指向 {:?}", items.get(handle_to_d));
    let removed = items.swap_remove(0); // 把最后一个 "d" 搬到下标 0
    println!("  swap_remove(0) 移除 {removed:?}, 现在 items = {items:?}");
    println!(
        "  handle_to_d 现在指向 {:?} (悬空: 越界)",
        items.get(handle_to_d)
    );
    println!("  \"d\" 实际搬到了下标 0 -> {:?}", items.first());
    // 另一个 handle 指向 "a" (下标 0)，现在悄悄指向了 "d": 没有 panic、没有 None，只是错了
    println!(
        "  原先指向 \"a\" 的下标 0 现在是 {:?} (串号，最危险)",
        items[0]
    );
}

// ---------------------------------------------------------------------------
// 3. Generational arena
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Handle {
    index: u32,
    generation: u32,
}

enum Slot<T> {
    Occupied {
        generation: u32,
        value: T,
    },
    Free {
        generation: u32,
        next_free: Option<u32>,
    },
}

struct Arena<T> {
    slots: Vec<Slot<T>>,
    free_head: Option<u32>,
    len: usize,
}

impl<T> Arena<T> {
    fn new() -> Self {
        Arena {
            slots: Vec::new(),
            free_head: None,
            len: 0,
        }
    }

    fn insert(&mut self, value: T) -> Handle {
        self.len += 1;
        match self.free_head {
            Some(index) => {
                // 复用空槽: 代数在 remove 时已经 +1
                let Slot::Free {
                    generation,
                    next_free,
                } = self.slots[index as usize]
                else {
                    unreachable!("free list points at an occupied slot");
                };
                self.free_head = next_free;
                self.slots[index as usize] = Slot::Occupied { generation, value };
                Handle { index, generation }
            }
            None => {
                let index = self.slots.len() as u32;
                self.slots.push(Slot::Occupied {
                    generation: 0,
                    value,
                });
                Handle {
                    index,
                    generation: 0,
                }
            }
        }
    }

    fn get(&self, h: Handle) -> Option<&T> {
        match self.slots.get(h.index as usize)? {
            Slot::Occupied { generation, value } if *generation == h.generation => Some(value),
            _ => None,
        }
    }

    fn get_mut(&mut self, h: Handle) -> Option<&mut T> {
        match self.slots.get_mut(h.index as usize)? {
            Slot::Occupied { generation, value } if *generation == h.generation => Some(value),
            _ => None,
        }
    }

    fn remove(&mut self, h: Handle) -> Option<T> {
        let slot = self.slots.get_mut(h.index as usize)?;
        match slot {
            Slot::Occupied { generation, .. } if *generation == h.generation => {
                let next_gen = h.generation + 1;
                // 换成 Free，取回旧值
                let old = std::mem::replace(
                    slot,
                    Slot::Free {
                        generation: next_gen,
                        next_free: self.free_head,
                    },
                );
                self.free_head = Some(h.index);
                self.len -= 1;
                match old {
                    Slot::Occupied { value, .. } => Some(value),
                    Slot::Free { .. } => unreachable!(),
                }
            }
            _ => None,
        }
    }

    fn iter(&self) -> impl Iterator<Item = (Handle, &T)> {
        self.slots.iter().enumerate().filter_map(|(i, s)| match s {
            Slot::Occupied { generation, value } => Some((
                Handle {
                    index: i as u32,
                    generation: *generation,
                },
                value,
            )),
            Slot::Free { .. } => None,
        })
    }
}

// Slot<T> 里 Free 变体不含 T，所以对任意 T 都可以 Copy 出 (generation, next_free)
// 这里为了 `let ... = self.slots[i]` 的模式匹配能按值读取 Free，需要让 Slot<T>: Copy 吗? 不需要:
// 下面的 `let else` 对 Free 变体只绑定 Copy 的字段，编译器允许从索引表达式里按字段拷贝。

fn section_generational() {
    println!("\n== 3. Generational arena ==");
    let mut arena: Arena<&str> = Arena::new();
    let h_alice = arena.insert("alice");
    let h_bob = arena.insert("bob");
    println!("  插入: alice={h_alice:?} bob={h_bob:?}");
    println!("  get(alice) = {:?}", arena.get(h_alice));
    if let Some(v) = arena.get_mut(h_bob) {
        *v = "bobby";
    }
    println!("  get_mut 修改后 get(bob) = {:?}", arena.get(h_bob));

    println!("  remove(alice) = {:?}", arena.remove(h_alice));
    println!(
        "  再 remove 同一个句柄 = {:?} (安全地返回 None)",
        arena.remove(h_alice)
    );
    let h_carol = arena.insert("carol"); // 复用 alice 的槽位 (index 相同)，但 generation 不同
    println!("  插入 carol = {h_carol:?} (index 复用, generation+1)");
    println!(
        "  stale handle get(alice) = {:?}  <- 旧句柄不会读到 carol",
        arena.get(h_alice)
    );
    println!("  get(carol) = {:?}", arena.get(h_carol));
    let mut live: Vec<_> = arena
        .iter()
        .map(|(h, v)| format!("{v}@{}.{}", h.index, h.generation))
        .collect();
    live.sort();
    println!("  存活 {} 个: {:?}", arena.len, live);
    println!(
        "  (生产环境别手写: 用 slotmap / generational-arena / slab + 自己的代数，见 x03-community-crates.md)"
    );
}

// ---------------------------------------------------------------------------
// 4. ECS 入门
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq)]
struct Position {
    x: f32,
    y: f32,
}

#[derive(Debug, Clone, Copy)]
struct Velocity {
    dx: f32,
    dy: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Entity(usize);

/// 实体就是下标; 组件按类型各存一个 Vec<Option<_>>，同一下标 = 同一个实体。
#[derive(Default)]
struct World {
    names: Vec<&'static str>,
    positions: Vec<Option<Position>>,
    velocities: Vec<Option<Velocity>>,
}

impl World {
    fn spawn(&mut self, name: &'static str) -> Entity {
        self.names.push(name);
        self.positions.push(None);
        self.velocities.push(None);
        Entity(self.names.len() - 1)
    }
    fn with_position(&mut self, e: Entity, x: f32, y: f32) -> &mut Self {
        self.positions[e.0] = Some(Position { x, y });
        self
    }
    fn with_velocity(&mut self, e: Entity, dx: f32, dy: f32) -> &mut Self {
        self.velocities[e.0] = Some(Velocity { dx, dy });
        self
    }
}

/// 系统(system): 一个遍历"同时拥有 Position 和 Velocity 的实体"的普通函数。
/// 注意借用: 同时可变借 positions、不可变借 velocities，因为它们是**不同的字段**(split borrow)。
fn movement_system(world: &mut World, dt: f32) {
    for (pos, vel) in world.positions.iter_mut().zip(&world.velocities) {
        if let (Some(p), Some(v)) = (pos, vel) {
            p.x += v.dx * dt;
            p.y += v.dy * dt;
        }
    }
}

fn section_ecs() {
    println!("\n== 4. ECS 入门: 实体=id, 组件=并行 Vec, 系统=函数 ==");
    let mut w = World::default();
    let ball = w.spawn("ball");
    let wall = w.spawn("wall");
    let ghost = w.spawn("ghost");
    w.with_position(ball, 0.0, 10.0)
        .with_velocity(ball, 1.0, -2.0);
    w.with_position(wall, 5.0, 5.0); // 没有速度: 不会被 movement_system 处理
    w.with_velocity(ghost, 9.0, 9.0); // 没有位置: 同样跳过
    for step in 1..=2 {
        movement_system(&mut w, 0.5);
        println!(
            "  第 {step} 步: ball={:?} wall={:?} ghost={:?}",
            w.positions[ball.0], w.positions[wall.0], w.positions[ghost.0]
        );
    }
    println!("  组件缺失 = None: 不需要继承层次，靠'有哪些组件'决定行为");
}

fn main() {
    section_graph();
    section_swap_remove_trap();
    section_generational();
    section_ecs();
}
