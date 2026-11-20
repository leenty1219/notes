//! # c04_partial_move_and_mem：部分移动，循环/闭包/match 里的移动，mem::take / replace / swap
//!
//! 运行：`cargo run -p lab --bin c04_partial_move_and_mem`
//!
//! ## 观察什么
//! - 部分移动：从结构体里搬走一个字段后，其它字段仍可单独使用，但整个结构体不能再整体使用。
//! - `for x in vec` 会 move 整个 Vec；`for x in &vec` 只借用。
//! - `move` 闭包把变量搬进闭包里。
//! - `match` 里绑定非 Copy 字段会 move；加 `ref` 或匹配 `&value` 则只借用。
//! - 「不能从 &mut 后面搬走东西」的三个出路：`mem::take` / `mem::replace` / `Option::take`。
//!
//! ## 试着改改
//! 1. 部分移动之后，尝试 `println!("{person:?}")` → E0382（partially moved value）。
//! 2. 循环 `for s in names` 之后再用 `names` → E0382。把循环改成 `for s in &names` 就好了。
//! 3. 在步骤 5 里写 `let s = r.name;`（r 是 &mut Node）→ E0507（cannot move out of ... behind a mutable reference）。
//! 4. 在 `move` 闭包之后使用被搬走的 String → E0382。

use std::mem;

fn step(n: u32, title: &str) {
    println!("\n── 步骤 {n}：{title} ──");
}

#[derive(Debug)]
struct Person {
    name: String,
    email: String,
    age: u32, // Copy 字段：「搬」它其实是拷贝
}

#[derive(Debug)]
enum Message {
    Text(String),
    Ping,
}

#[derive(Debug, Default)]
struct Node {
    name: String,
    children: Vec<String>,
    next: Option<Box<Node>>,
}

fn main() {
    println!("=== 部分移动、各种场景下的 move、mem::take/replace/swap ===");

    step(1, "部分移动（partial move）");
    let person = Person {
        name: "小红".to_string(),
        email: "hong@example.com".to_string(),
        age: 18,
    };
    let name = person.name; // 只搬走 name 字段
    println!("  搬走的 name = {name}");
    println!(
        "  其它字段仍可用：email = {}, age = {}",
        person.email, person.age
    );
    // println!("{person:?}"); // ← E0382: borrow of partially moved value: `person`
    println!("  整个 person 不能再整体使用（也不能整体 Debug 打印），因为 name 已经不在里面了");

    step(2, "循环里的 move：for x in vec 会吃掉整个 Vec");
    let names = vec!["甲".to_string(), "乙".to_string(), "丙".to_string()];
    for n in &names {
        // n 是 &String：只借用，循环后 names 还在
        print!("  借用遍历 {n}");
    }
    println!();
    println!("  循环后 names 仍可用，长度 = {}", names.len());
    for n in names {
        // 这里 names 被 move 进迭代器；n 是 String（拥有所有权）
        print!("  拥有遍历 {n}");
    }
    println!();
    // println!("{}", names.len()); // ← E0382: borrow of moved value: `names`

    step(3, "闭包里的 move：move 关键字把变量搬进闭包");
    let owned = String::from("被闭包带走");
    let closure = move || println!("  闭包里使用：{owned}");
    closure();
    closure(); // 只读闭包可以多次调用（它实现了 Fn）
    // println!("{owned}"); // ← E0382：owned 已被搬进闭包
    let text = String::from("hello");
    let consume = move || text; // 闭包体把 text 返回出去 → 这个闭包只能调用一次（FnOnce）
    let back = consume();
    println!("  FnOnce 闭包还回来了：{back}");

    step(4, "match 里的 move：绑定非 Copy 内容会搬走");
    let msg = Message::Text("你好".to_string());
    match msg {
        Message::Text(s) => println!("  s 拥有了字符串：{s}"), // s 从 msg 里搬出来
        Message::Ping => println!("  ping"),
    }
    // println!("{msg:?}"); // ← E0382：msg 已被部分移动
    let msg2 = Message::Text("再来".to_string());
    match &msg2 {
        // 匹配引用：s 的类型是 &String（match ergonomics），不搬走
        Message::Text(s) => println!("  借用匹配：{s}"),
        Message::Ping => println!("  ping"),
    }
    println!("  msg2 仍可用：{msg2:?}");
    let msg3 = Message::Text("ref 关键字".to_string());
    match msg3 {
        Message::Text(ref s) => println!("  ref 绑定：{s}（老式写法，现在多用 match &msg3）"),
        Message::Ping => {}
    }
    println!(
        "  msg3 仍可用：{msg3:?}；顺便构造一个无数据变体：{:?}",
        Message::Ping
    );

    step(5, "不能从 &mut 后面直接搬走：用 mem::take / replace / swap");
    let mut node = Node {
        name: "根".to_string(),
        children: vec!["a".into(), "b".into()],
        next: None,
    };
    let r = &mut node;
    // let s = r.name;        // ← E0507: cannot move out of `r.name` which is behind a mutable reference
    let old_name = mem::take(&mut r.name); // 取走，原处留下 Default（空 String）
    println!(
        "  mem::take 取走 name = {old_name:?}，原处现在 = {:?}",
        r.name
    );
    let old_children = mem::replace(&mut r.children, vec!["新的孩子".to_string()]); // 取走并换入指定的值
    println!(
        "  mem::replace 取走 children = {old_children:?}，换成 {:?}",
        r.children
    );
    let mut other = vec!["x".to_string()];
    mem::swap(&mut r.children, &mut other); // 交换两个 &mut
    println!(
        "  mem::swap 之后：node.children = {:?}，other = {other:?}",
        r.children
    );

    step(6, "Option::take：链表/树里最常用的「摘下来」");
    let mut list = Node {
        name: "头".into(),
        children: vec![],
        next: Some(Box::new(Node {
            name: "第二个".into(),
            ..Default::default()
        })),
    };
    let second = list.next.take(); // list.next 变成 None，second 拿到原来的 Box
    println!("  take 之后 list.next 是 None 吗？{}", list.next.is_none());
    println!("  摘下的节点名 = {:?}", second.map(|b| b.name));
    let mut slot = Some(5);
    let old = slot.replace(9); // 换入新值，返回旧值
    println!("  Option::replace：旧 = {old:?}，现 = {slot:?}");
    let got = slot.get_or_insert(100);
    *got += 1;
    println!("  get_or_insert 之后 slot = {slot:?}");

    step(7, "实战：在 &mut self 方法里「改状态并取走旧状态」");
    #[derive(Debug)]
    enum Conn {
        Idle,
        Busy(String),
    }
    impl Conn {
        fn finish(&mut self) -> Option<String> {
            // 想把 Busy(String) 里的 String 搬出来、同时把状态改成 Idle：
            match mem::replace(self, Conn::Idle) {
                Conn::Busy(job) => Some(job),
                Conn::Idle => None,
            }
        }
    }
    let mut c = Conn::Busy("下载文件".to_string());
    println!("  当前状态 {c:?}");
    println!("  finish 返回 {:?}，新状态 {c:?}", c.finish());
    println!("  再 finish 一次返回 {:?}", c.finish());

    println!("\n=== 结束 ===");
}
