//! # c15_linked_list：`Option<Box<Node>>` 单向链表（栈）与 `Rc`/`Weak` 双向链表
//!
//! 运行：`cargo run -p lab --bin c15_linked_list`
//!
//! ## 观察什么
//! - 单向链表是 Rust 里 `Box` 的最典型应用：`Option<Box<Node<T>>>`，`None` 就是链表尾，不需要 `Nil` 变体。
//! - `push`、`pop` 的关键写法：`Option::take()` 把头节点「拿走」，再接上新的头。
//! - `peek` / `peek_mut`：用 `as_ref()` / `as_mut()` 把 `&Option<Box<T>>` 变成 `Option<&Box<T>>`，再 `map` 出引用。
//! - 三种迭代器：`IntoIter`（消耗）、`Iter`（`&T`）、`IterMut`（`&mut T`），写法的难点在生命周期。
//! - `reverse`：只靠改指针，不分配新节点。
//! - 手写迭代式 `Drop`，避免长链表递归释放时栈溢出。
//! - 双向链表：`Rc<RefCell<Node>>`（next 强）+ `Weak`（prev 弱），能跑，但代码量和运行时开销明显更大。
//!   （标准库的 `LinkedList` 用 unsafe 裸指针实现，实战里 99% 的场景该用 `Vec` / `VecDeque`。）
//!
//! ## 试着改改
//! 1. 删掉 `impl<T> Drop for Stack<T>`，把步骤 7 里的节点数从 100_000 改成 1_000_000，用 debug 构建运行 → 栈溢出。
//! 2. 在 `peek` 里把 `.as_ref()` 去掉 → E0507（cannot move out of `self.head` which is behind a shared reference），同时还会报 E0515。
//! 3. 在 `iter_mut` 里把 `.as_deref_mut()` 换成 `.as_mut().map(|n| &mut **n)`，体会它们等价。
//! 4. 想想：为什么 `push` 里要写 `next: self.head.take()` 而不是 `next: self.head`？（后者 E0507。）
//! 5. 阅读推荐：Learn Rust With Entirely Too Many Linked Lists（rust-unofficial.github.io/too-many-lists）。

use std::cell::RefCell;
use std::rc::{Rc, Weak};

fn step(n: u32, title: &str) {
    println!("\n── [{n}] {title} ──");
}

// ═══════════════════ 单向链表：栈 ═══════════════════
struct Node<T> {
    elem: T,
    next: Link<T>,
}

type Link<T> = Option<Box<Node<T>>>;

pub struct Stack<T> {
    head: Link<T>,
    len: usize,
}

impl<T> Stack<T> {
    pub fn new() -> Self {
        Stack { head: None, len: 0 }
    }

    pub fn push(&mut self, elem: T) {
        let new = Box::new(Node {
            elem,
            next: self.head.take(), // 把旧头「拿走」，原位置留下 None；然后旧头成为新节点的 next
        });
        self.head = Some(new);
        self.len += 1;
    }

    pub fn pop(&mut self) -> Option<T> {
        self.head.take().map(|node| {
            self.head = node.next; // 搬出 Box 里的 next（Box 允许从里面搬出字段）
            self.len -= 1;
            node.elem
        })
    }

    pub fn peek(&self) -> Option<&T> {
        self.head.as_ref().map(|node| &node.elem)
    }

    pub fn peek_mut(&mut self) -> Option<&mut T> {
        self.head.as_mut().map(|node| &mut node.elem)
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.head.is_none()
    }

    /// 反转：逐个把节点从旧链摘下来，挂到新链头。没有新分配，O(n)。
    pub fn reverse(&mut self) {
        let mut prev: Link<T> = None;
        let mut cur = self.head.take();
        while let Some(mut node) = cur {
            cur = node.next.take(); // 取下一个
            node.next = prev; // 当前节点指回前面
            prev = Some(node);
        }
        self.head = prev;
    }

    pub fn iter(&self) -> Iter<'_, T> {
        Iter {
            next: self.head.as_deref(),
        } // Option<Box<Node>> → Option<&Node>
    }

    pub fn iter_mut(&mut self) -> IterMut<'_, T> {
        IterMut {
            next: self.head.as_deref_mut(),
        }
    }
}

impl<T> Default for Stack<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> Drop for Stack<T> {
    fn drop(&mut self) {
        // 迭代式释放：避免默认的递归 drop 在长链表上爆栈
        let mut cur = self.head.take();
        while let Some(mut node) = cur {
            cur = node.next.take();
        }
    }
}

// ---- IntoIter：消耗栈，按弹出顺序产出 ----
pub struct IntoIter<T>(Stack<T>);

impl<T> IntoIterator for Stack<T> {
    type Item = T;
    type IntoIter = IntoIter<T>;
    fn into_iter(self) -> IntoIter<T> {
        IntoIter(self)
    }
}
impl<T> Iterator for IntoIter<T> {
    type Item = T;
    fn next(&mut self) -> Option<T> {
        self.0.pop()
    }
}

// ---- Iter：产出 &T ----
pub struct Iter<'a, T> {
    next: Option<&'a Node<T>>,
}
impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;
    fn next(&mut self) -> Option<&'a T> {
        self.next.map(|node| {
            self.next = node.next.as_deref();
            &node.elem
        })
    }
}

// ---- IterMut：产出 &mut T ----
pub struct IterMut<'a, T> {
    next: Option<&'a mut Node<T>>,
}
impl<'a, T> Iterator for IterMut<'a, T> {
    type Item = &'a mut T;
    fn next(&mut self) -> Option<&'a mut T> {
        // &mut 不是 Copy，所以必须用 take() 把 self.next 先拿出来
        self.next.take().map(|node| {
            self.next = node.next.as_deref_mut();
            &mut node.elem
        })
    }
}

// 让 for x in &stack / for x in &mut stack 能用
impl<'a, T> IntoIterator for &'a Stack<T> {
    type Item = &'a T;
    type IntoIter = Iter<'a, T>;
    fn into_iter(self) -> Iter<'a, T> {
        self.iter()
    }
}
impl<'a, T> IntoIterator for &'a mut Stack<T> {
    type Item = &'a mut T;
    type IntoIter = IterMut<'a, T>;
    fn into_iter(self) -> IterMut<'a, T> {
        self.iter_mut()
    }
}

// ═══════════════════ 双向链表：Rc + Weak ═══════════════════
type StrongLink<T> = Option<Rc<RefCell<DNode<T>>>>;

struct DNode<T> {
    elem: T,
    next: StrongLink<T>, // 往后：强引用（所有权沿着 next 链条流动）
    prev: Option<Weak<RefCell<DNode<T>>>>, // 往前：弱引用（避免环）
}

struct Deque<T> {
    head: StrongLink<T>,
    tail: StrongLink<T>, // 尾巴额外有一个强引用，所以节点的 strong_count 可能是 2
}

impl<T> Deque<T> {
    fn new() -> Self {
        Deque {
            head: None,
            tail: None,
        }
    }

    fn push_back(&mut self, elem: T) {
        let node = Rc::new(RefCell::new(DNode {
            elem,
            next: None,
            prev: None,
        }));
        match self.tail.take() {
            Some(old_tail) => {
                node.borrow_mut().prev = Some(Rc::downgrade(&old_tail));
                old_tail.borrow_mut().next = Some(Rc::clone(&node));
                self.tail = Some(node);
            }
            None => {
                self.head = Some(Rc::clone(&node));
                self.tail = Some(node);
            }
        }
    }

    fn push_front(&mut self, elem: T) {
        let node = Rc::new(RefCell::new(DNode {
            elem,
            next: None,
            prev: None,
        }));
        match self.head.take() {
            Some(old_head) => {
                old_head.borrow_mut().prev = Some(Rc::downgrade(&node));
                node.borrow_mut().next = Some(old_head);
                self.head = Some(node);
            }
            None => {
                self.tail = Some(Rc::clone(&node));
                self.head = Some(node);
            }
        }
    }

    fn pop_front(&mut self) -> Option<T> {
        self.head.take().map(|old_head| {
            match old_head.borrow_mut().next.take() {
                Some(new_head) => {
                    new_head.borrow_mut().prev = None;
                    self.head = Some(new_head);
                }
                None => {
                    self.tail = None; // 只剩一个节点：tail 也要放手，否则 try_unwrap 会失败
                }
            }
            // 现在 old_head 应当是唯一的强引用
            Rc::try_unwrap(old_head)
                .ok()
                .expect("还有别人持有头节点")
                .into_inner()
                .elem
        })
    }

    fn pop_back(&mut self) -> Option<T> {
        self.tail.take().map(|old_tail| {
            match old_tail.borrow_mut().prev.take().and_then(|w| w.upgrade()) {
                Some(new_tail) => {
                    new_tail.borrow_mut().next = None; // 切断前一个节点对 old_tail 的强引用
                    self.tail = Some(new_tail);
                }
                None => {
                    self.head = None;
                }
            }
            Rc::try_unwrap(old_tail)
                .ok()
                .expect("还有别人持有尾节点")
                .into_inner()
                .elem
        })
    }

    fn to_vec(&self) -> Vec<T>
    where
        T: Clone,
    {
        let mut out = vec![];
        let mut cur = self.head.clone();
        while let Some(node) = cur {
            out.push(node.borrow().elem.clone());
            cur = node.borrow().next.clone();
        }
        out
    }
}

impl<T> Drop for Deque<T> {
    fn drop(&mut self) {
        while self.pop_front().is_some() {} // 迭代式清空，同样避免递归爆栈
    }
}

fn main() {
    step(1, "push / pop / peek");
    let mut s = Stack::new();
    println!(
        "    新栈：is_empty = {}，peek = {:?}",
        s.is_empty(),
        s.peek()
    );
    s.push(1);
    s.push(2);
    s.push(3);
    println!(
        "    push 1,2,3 后：len = {}，peek = {:?}",
        s.len(),
        s.peek()
    );
    println!("    pop = {:?}，pop = {:?}", s.pop(), s.pop());
    println!("    len = {}，peek = {:?}", s.len(), s.peek());
    println!("    pop = {:?}，再 pop = {:?}（空了）", s.pop(), s.pop());

    step(2, "peek_mut：就地改栈顶");
    s.push(10);
    s.push(20);
    if let Some(top) = s.peek_mut() {
        *top += 1;
    }
    println!("    栈顶被改成 {:?}", s.peek());
    if let Some(v) = s.peek_mut() {
        *v *= 2;
    }
    println!("    再翻倍后 {:?}", s.peek());

    step(3, "三种迭代");
    let mut s: Stack<i32> = Stack::new();
    for i in 1..=5 {
        s.push(i);
    }
    let seen: Vec<&i32> = s.iter().collect();
    println!("    iter（&T，不消耗）：{seen:?}");
    for v in s.iter_mut() {
        *v *= 10;
    }
    println!(
        "    iter_mut 全部 ×10 后：{:?}",
        s.iter().collect::<Vec<_>>()
    );
    for v in &mut s {
        *v += 1; // for x in &mut stack
    }
    let mut total = 0;
    for v in &s {
        total += v; // for x in &stack
    }
    println!("    for 循环（&mut / &）加 1 并求和：total = {total}");
    println!(
        "    迭代器适配器照常可用：奇数个数 = {}",
        s.iter().filter(|&&v| v % 2 == 1).count()
    );
    let drained: Vec<i32> = s.into_iter().collect(); // 消耗，s 之后不可用
    println!("    into_iter（消耗）按弹出顺序：{drained:?}");

    step(4, "reverse：只改指针，不分配");
    let mut s = Stack::new();
    for c in ['a', 'b', 'c', 'd'] {
        s.push(c);
    }
    println!("    反转前：{:?}", s.iter().collect::<String>());
    s.reverse();
    println!("    反转后：{:?}", s.iter().collect::<String>());

    step(5, "泛型：存 String，peek 借用不拿走");
    let mut names = Stack::new();
    names.push(String::from("Alice"));
    names.push(String::from("Bob"));
    if let Some(top) = names.peek() {
        println!("    栈顶（借用）= {top}，长度 = {}", top.len());
    }
    println!("    pop 拿到所有权：{:?}", names.pop());

    step(6, "一个会说话的元素：确认 Drop 的顺序");
    struct Loud(u8);
    impl Drop for Loud {
        fn drop(&mut self) {
            println!("      （drop）Loud({})", self.0);
        }
    }
    {
        let mut st = Stack::new();
        st.push(Loud(1));
        st.push(Loud(2));
        st.push(Loud(3));
        println!("    离开作用域，从栈顶往下释放：");
    }

    step(7, "十万个节点：迭代式 Drop 不会栈溢出");
    {
        let mut big = Stack::new();
        for i in 0..100_000u32 {
            big.push(i);
        }
        println!(
            "    len = {}，求和 = {}",
            big.len(),
            big.iter().map(|&x| x as u64).sum::<u64>()
        );
    }
    println!("    正常释放");

    step(
        8,
        "双向链表（Rc + Weak）：push_front / push_back / pop_front / pop_back",
    );
    let mut dq = Deque::new();
    dq.push_back(2);
    dq.push_back(3);
    dq.push_front(1);
    dq.push_back(4);
    println!("    当前内容：{:?}", dq.to_vec());
    println!(
        "    pop_front = {:?}，pop_back = {:?}",
        dq.pop_front(),
        dq.pop_back()
    );
    println!("    剩下：{:?}", dq.to_vec());
    println!(
        "    pop_back = {:?}，pop_back = {:?}，再 pop_back = {:?}",
        dq.pop_back(),
        dq.pop_back(),
        dq.pop_back()
    );
    println!(
        "    代价：每个节点 Rc 计数 + RefCell 标志 + Weak，API 里到处是 borrow()/clone()/try_unwrap。"
    );
    println!("    结论：想要双端队列，直接用 std::collections::VecDeque。");

    println!("\n全部完成");
}
