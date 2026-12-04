//! # c15_rc_basics：`Rc<T>` 引用计数：共享所有权
//!
//! 运行：`cargo run -p lab --bin c15_rc_basics`
//!
//! ## 观察什么
//! - 每一步都打印 `Rc::strong_count`：`Rc::clone` +1，变量离开作用域 -1，归零时才释放数据。
//! - 官方例子：两个链表共享同一个尾巴（`a` 被 `b`、`c` 共享），而 `Box` 做不到（E0382）。
//! - `Rc::ptr_eq`：比较「是不是同一份数据」而不是「值相等」。
//! - `Rc::try_unwrap` / `Rc::into_inner`：计数为 1 时把数据拿回来。
//! - `Rc::get_mut`：只有唯一所有者时才给 `&mut T`。
//! - `Rc::make_mut`：写时克隆（clone-on-write）：共享就先复制一份，独占就原地改。
//! - `Rc::new_cyclic`：构造时就能拿到指向自己的 `Weak`。
//! - `Rc<str>` / `Rc<[T]>`：不可变共享字符串/切片，比 `Rc<String>` 少一层间接。
//! - `Rc` 是 `!Send`：不能跨线程（见本章文档的「Rc vs Arc」）。
//!
//! ## 试着改改
//! 1. 把步骤 1 中 `Rc::clone(&a)` 都改成 `a.clone()`，输出不变，但社区约定写 `Rc::clone(&a)`（一眼分出「廉价计数」与「深拷贝」）。
//! 2. 步骤 2：把 `Rc<List>` 改成 `Box<List>`，让 `b`、`c` 都使用 `a` → 编译错误 E0382（`a` 已被移动）。
//! 3. 在步骤 4 里先 `let w = Rc::downgrade(&shared);`，再对 `Rc::try_unwrap`：仍可成功（只看强引用）；`Rc::get_mut` 也会成功吗？试试。
//! 4. 把 `Rc` 换成线程里使用：`std::thread::spawn(move || println!("{a}"))` → E0277（`Rc<..>` cannot be sent between threads safely）。
//! 5. 对 `Rc<Vec<i32>>` 写 `rc.push(1)` → E0596（Rc 只给 `&T`，要可变请配 `RefCell` 或用 `make_mut`）。

use std::rc::Rc;

fn step(n: u32, title: &str) {
    println!("\n── [{n}] {title} ──");
}

#[derive(Debug)]
#[allow(dead_code)] // 字段只通过 Debug 输出被「读」，dead_code 分析会忽略 derive(Debug)，所以加个说明性的 allow
enum List {
    Cons(i32, Rc<List>),
    Nil,
}
use List::{Cons, Nil};

struct Noisy(&'static str);
impl Drop for Noisy {
    fn drop(&mut self) {
        println!("    （drop）{} 真正被释放", self.0);
    }
}

#[derive(Debug, Clone, PartialEq)]
struct Config {
    name: String,
    retries: u32,
}

fn main() {
    step(1, "strong_count：clone +1，离开作用域 -1");
    let a = Rc::new(Noisy("共享数据"));
    println!("    创建 a 之后：count = {}", Rc::strong_count(&a));
    let b = Rc::clone(&a); // 只增加计数，不复制数据
    println!("    clone 成 b 之后：count = {}", Rc::strong_count(&a));
    {
        let c = Rc::clone(&a);
        println!(
            "    内层作用域里再 clone 成 c：count = {}",
            Rc::strong_count(&c)
        );
    }
    println!("    c 离开作用域后：count = {}", Rc::strong_count(&a));
    drop(b);
    println!("    drop(b) 之后：count = {}", Rc::strong_count(&a));
    println!("    现在 drop(a)，计数归零，才会看到真正的释放：");
    drop(a);

    step(2, "官方例子：两个列表共享同一个尾巴");
    let tail = Rc::new(Cons(5, Rc::new(Cons(10, Rc::new(Nil)))));
    println!("    创建 tail 后：count = {}", Rc::strong_count(&tail));
    let _b = Cons(3, Rc::clone(&tail));
    println!("    创建 b 后：count = {}", Rc::strong_count(&tail));
    {
        let _c = Cons(4, Rc::clone(&tail));
        println!("    创建 c 后：count = {}", Rc::strong_count(&tail));
    }
    println!("    c 离开作用域后：count = {}", Rc::strong_count(&tail));
    println!("    Debug 输出 b：{_b:?}");

    step(3, "ptr_eq：同一份数据 vs 值相等");
    let x = Rc::new(Config {
        name: "svc".into(),
        retries: 3,
    });
    let y = Rc::clone(&x);
    let z = Rc::new(Config {
        name: "svc".into(),
        retries: 3,
    });
    println!(
        "    x == y：{}，ptr_eq(x, y)：{}",
        x == y,
        Rc::ptr_eq(&x, &y)
    );
    println!(
        "    x == z：{}，ptr_eq(x, z)：{}（值相同，但不是同一份）",
        x == z,
        Rc::ptr_eq(&x, &z)
    );

    step(4, "try_unwrap / into_inner / get_mut：什么时候能拿回所有权");
    let shared = Rc::new(String::from("data"));
    let other = Rc::clone(&shared);
    println!("    count = {}", Rc::strong_count(&shared));
    let mut shared = match Rc::try_unwrap(shared) {
        Ok(s) => Rc::new(s), // 不会走到这里：还有 other 持有
        Err(back) => {
            // 失败时原来的 Rc 原封不动还给你，所以不会丢数据
            println!(
                "    try_unwrap 失败（还有别人持有），Rc 被还回来了，count = {}",
                Rc::strong_count(&back)
            );
            back
        }
    };
    println!(
        "    此时 get_mut 是否可用：{}（count = 2，不是唯一所有者）",
        Rc::get_mut(&mut shared).is_some()
    );
    drop(other);
    println!("    other 被丢弃后，count = {}", Rc::strong_count(&shared));
    if let Some(s) = Rc::get_mut(&mut shared) {
        s.push_str("+edited"); // 唯一所有者：可以改
        println!("    get_mut 成功，改成：{s}");
    }
    let s: String = Rc::try_unwrap(shared).expect("计数为 1，应该成功");
    println!("    try_unwrap 成功，拿到 String：{s}");
    // Rc::into_inner(rc) 与 try_unwrap(rc).ok() 类似，但当多个线程/位置同时 drop 最后两个引用时不会两边都失败
    let solo = Rc::new(7);
    let dup = Rc::clone(&solo);
    println!(
        "    into_inner(solo) 在还有 dup 时返回 {:?}",
        Rc::into_inner(solo)
    );
    println!(
        "    同时 dup 也是最后一个了，into_inner(dup) = {:?}",
        Rc::into_inner(dup)
    );

    step(5, "make_mut：写时克隆 (clone-on-write)");
    let mut cfg_a = Rc::new(Config {
        name: "base".into(),
        retries: 1,
    });
    let cfg_b = Rc::clone(&cfg_a);
    println!(
        "    改之前：ptr_eq = {}，count = {}",
        Rc::ptr_eq(&cfg_a, &cfg_b),
        Rc::strong_count(&cfg_a)
    );
    Rc::make_mut(&mut cfg_a).retries = 99; // 有别人共享 → 先把数据克隆一份给 cfg_a，再修改
    println!("    make_mut 之后：cfg_a = {cfg_a:?}，cfg_b = {cfg_b:?}");
    println!(
        "    ptr_eq = {}（已经分家了），cfg_b 的 count = {}",
        Rc::ptr_eq(&cfg_a, &cfg_b),
        Rc::strong_count(&cfg_b)
    );
    Rc::make_mut(&mut cfg_a).retries += 1; // 现在独占，原地修改，没有克隆
    println!(
        "    独占时再 make_mut：原地修改，retries = {}",
        cfg_a.retries
    );
    println!("    （这是「持久化数据结构」/ 不可变共享快照的常用手法）");

    step(6, "Rc<str> 与 Rc<[T]>：更省的共享只读数据");
    let name: Rc<str> = Rc::from("shared name");
    let name2 = Rc::clone(&name);
    let nums: Rc<[i32]> = Rc::from(vec![1, 2, 3]);
    println!(
        "    name = {name}，count = {}；nums = {nums:?}，len = {}",
        Rc::strong_count(&name2),
        nums.len()
    );
    println!(
        "    size_of::<Rc<String>>() = {}，size_of::<Rc<str>>() = {}",
        std::mem::size_of::<Rc<String>>(),
        std::mem::size_of::<Rc<str>>()
    );

    step(7, "Rc::new_cyclic：构造时拿到指向自己的 Weak");
    struct Node {
        me: std::rc::Weak<Node>,
        id: u32,
    }
    let n = Rc::new_cyclic(|weak_self| Node {
        me: weak_self.clone(),
        id: 1,
    });
    println!(
        "    n.id = {}，n.me 升级成功：{}",
        n.id,
        n.me.upgrade().is_some()
    );
    println!(
        "    strong = {}，weak = {}",
        Rc::strong_count(&n),
        Rc::weak_count(&n)
    );

    step(8, "Rc 不是线程安全的：这一段只在注释里");
    println!(
        "    std::thread::spawn(move || println!(\"{{a}}\")) 对 Rc 会报 E0277：Rc<..> cannot be sent between threads safely"
    );
    println!("    多线程请换 Arc，见 ch16-concurrency.md");

    println!("\n全部完成（_b 与 tail 在 main 结束时释放）");
}
