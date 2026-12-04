//! # a17 · async 递归：为什么必须 `Box::pin`
//!
//! 运行：`cargo run -p lab-ext --bin a17_async_recursion_box`
//!
//! 背景：`async fn` 编译成一个状态机结构体，它的大小在编译期必须确定。
//! 如果 `async fn f` 在函数体里 `.await` 了自己（`f(..).await`），
//! 那么 f 的状态机里就要装下 f 自己的状态机——无限大。编译器报错 **E0733**：
//! `recursion in an async fn requires boxing`。
//!
//! 解法：把递归调用装进堆（`Box::pin(f(..)).await`）。
//! 堆上的 future 只占一个指针的大小，状态机的大小就有限了。
//!
//! 观察什么：
//! - [1] 最典型例子：遍历内存里的“目录树”并异步统计大小；
//! - [2] 经典的斐波那契：每层递归都要 `Box::pin`，注意它是指数级复杂度，只是演示；
//! - [3] 另一种写法：写一个返回 `Pin<Box<dyn Future<Output = T> + Send + '_>>` 的普通 fn
//!   （Rust 1.77 之前唯一的写法；现在仍常见于 trait 对象和旧代码里）；
//! - [4] 用显式的栈/队列把递归改成循环：通常最好，没有堆分配，也没有栈溢出的风险。
//!
//! 试着改改：
//! 1. 把 [1] 里的 `Box::pin(dir_size(child))` 改成 `dir_size(child)`，观察 E0733
//!    `recursion in an async fn requires boxing`（编译错误信息里会建议你用 `Box::pin`）；
//! 2. 把 `dir_size` 的返回类型里的 `+ Send` 去掉，再 `tokio::spawn` 它，观察 `Send` 相关错误（E0277）；
//! 3. 把 [4] 的 `VecDeque` 换成 `Vec`（pop 从尾部），观察遍历顺序从“广度优先”变成“深度优先”；
//! 4. 在 [2] 里把 n 调大到 30，观察耗时爆炸（指数复杂度；async 不会让算法变快）。

use std::collections::VecDeque;
use std::time::Duration;
use tokio::time::sleep;

/// 内存里的“文件系统”节点。
#[derive(Debug)]
enum Node {
    File {
        name: &'static str,
        size: u64,
    },
    Dir {
        name: &'static str,
        children: Vec<Node>,
    },
}

fn sample_tree() -> Node {
    Node::Dir {
        name: "root",
        children: vec![
            Node::File {
                name: "a.txt",
                size: 100,
            },
            Node::Dir {
                name: "src",
                children: vec![
                    Node::File {
                        name: "main.rs",
                        size: 300,
                    },
                    Node::File {
                        name: "lib.rs",
                        size: 250,
                    },
                    Node::Dir {
                        name: "empty",
                        children: vec![],
                    },
                ],
            },
            Node::Dir {
                name: "docs",
                children: vec![Node::File {
                    name: "readme.md",
                    size: 50,
                }],
            },
        ],
    }
}

/// [1] async fn 直接递归：必须把递归调用 Box::pin。
/// Rust 1.77 起，这样写就能编译（之前要用 async-recursion crate 或返回 Pin<Box<dyn Future>>）。
async fn dir_size(node: &Node, depth: usize) -> u64 {
    // 每进入一个节点模拟 1ms 的“异步 IO”
    sleep(Duration::from_millis(1)).await;
    match node {
        Node::File { name, size } => {
            println!("    {}文件 {name}：{size}", "  ".repeat(depth));
            *size
        }
        Node::Dir { name, children } => {
            println!("    {}目录 {name}/", "  ".repeat(depth));
            let mut total = 0;
            for child in children {
                // 关键：Box::pin(...) 把递归的 future 放到堆上，状态机大小不再无限
                total += Box::pin(dir_size(child, depth + 1)).await;
            }
            total
        }
    }
}

/// [2] 斐波那契：两路递归。
async fn fib(n: u32) -> u64 {
    if n < 2 {
        n as u64
    } else {
        // 注意：这里用 + 连接两个 await，是依次执行（不是并发）。
        Box::pin(fib(n - 1)).await + Box::pin(fib(n - 2)).await
    }
}

/// [3] 老式写法：普通 fn，返回装箱的 future。
/// `+ Send` 让这个 future 能被 tokio::spawn；`'_` 表示它借用了参数 node。
fn dir_size_boxed(node: &Node) -> std::pin::Pin<Box<dyn Future<Output = u64> + Send + '_>> {
    Box::pin(async move {
        match node {
            Node::File { size, .. } => *size,
            Node::Dir { children, .. } => {
                let mut total = 0;
                for c in children {
                    total += dir_size_boxed(c).await; // 这里不需要再 Box::pin：函数本身已经返回 Box
                }
                total
            }
        }
    })
}

/// [4] 改成循环：显式队列（广度优先）。没有递归，也就没有装箱。
async fn dir_size_iterative(root: &Node) -> u64 {
    let mut queue: VecDeque<&Node> = VecDeque::new();
    queue.push_back(root);
    let mut total = 0;
    let mut visited = Vec::new();
    while let Some(node) = queue.pop_front() {
        sleep(Duration::from_millis(1)).await;
        match node {
            Node::File { name, size } => {
                visited.push(*name);
                total += size;
            }
            Node::Dir { name, children } => {
                visited.push(*name);
                queue.extend(children.iter());
            }
        }
    }
    println!("    广度优先访问顺序：{visited:?}");
    total
}

#[tokio::main]
async fn main() {
    let tree = sample_tree();

    println!("[1] async fn 递归 + Box::pin");
    let total = dir_size(&tree, 0).await;
    println!("    总大小 = {total}");

    println!("[2] 递归斐波那契（每层 Box::pin）");
    println!("    fib(15) = {}", fib(15).await);

    println!("[3] 返回 Pin<Box<dyn Future + Send>> 的老式写法（可以 spawn）");
    // 借用 tree 的 future 不是 'static，不能直接 tokio::spawn；这里用 await。
    println!("    总大小 = {}", dir_size_boxed(&tree).await);
    // 用 Arc 共享所有权后才能 spawn（任务要求 'static）：
    let shared = std::sync::Arc::new(sample_tree());
    let s2 = shared.clone();
    let h = tokio::spawn(async move { dir_size_boxed(&s2).await });
    println!("    spawn 版总大小 = {}", h.await.unwrap());

    println!("[4] 用队列把递归改成循环");
    println!("    总大小 = {}", dir_size_iterative(&tree).await);
}
