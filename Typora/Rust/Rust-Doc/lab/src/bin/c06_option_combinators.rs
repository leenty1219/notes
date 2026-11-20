//! # c06_option_combinators：`Option<T>` 的组合子大全（map / and_then / ok_or / take / ? ...）
//!
//! 运行：`cargo run -p lab --bin c06_option_combinators`
//!
//! ## 观察什么
//! - Rust 没有 null：「可能没有值」必须写成 `Option<T>`，编译器强迫你处理 `None`。
//! - 不想写一大堆 `match`，就用组合子：`map` 变换里面的值、`and_then` 链接「可能失败」的步骤、
//!   `unwrap_or*` 给默认值、`ok_or` 转成 `Result`。
//! - `as_ref()` / `as_mut()` / `as_deref()`：不消耗 Option，只借用里面的值。
//! - `take()` / `replace()`：把值「摘出来」并留下 None / 新值，链表和状态机常用。
//! - `?` 运算符在返回 `Option` 的函数里也能用：遇到 None 立刻提前返回 None。
//!
//! ## 试着改改
//! 1. 写 `let x: i32 = 5; let y = x + Some(3);` → E0277（cannot add `Option<{integer}>` to `i32`）。
//! 2. 对 `Option<String>` 调用两次 `.unwrap()`（第二次在第一次之后）→ E0382（unwrap 消耗了 self）。改成 `.as_ref().unwrap()` 就行。
//! 3. 在返回 `i32` 的函数里用 `?` 作用于 Option → E0277（the `?` operator can only be used in a function that returns `Result` or `Option`）。
//! 4. 把步骤 9 的 `get(10).unwrap()` 留着运行，会 panic（called `Option::unwrap()` on a `None` value）。

// 本 demo 的目的就是在「字面量」上演示每个组合子，所以 clippy 会抱怨「对着 Some(5) 调 unwrap 没意义」之类。
// 真实代码里这些值来自函数返回值，不会触发这些 lint。
#![allow(
    clippy::unnecessary_literal_unwrap,
    clippy::unnecessary_lazy_evaluations,
    clippy::unnecessary_map_on_constructor
)]

fn step(n: u32, title: &str) {
    println!("\n── 步骤 {n}：{title} ──");
}

#[derive(Debug)]
struct User {
    name: String,
    email: Option<String>,
    age: Option<u8>,
}

/// 查找用户：模拟「可能找不到」
fn find_user(id: u32) -> Option<User> {
    match id {
        1 => Some(User {
            name: "Alice".into(),
            email: Some("alice@example.com".into()),
            age: Some(30),
        }),
        2 => Some(User {
            name: "Bob".into(),
            email: None,
            age: Some(17),
        }),
        _ => None,
    }
}

/// `?` 在 Option 里：任何一步是 None，整个函数立刻返回 None。
fn email_domain(id: u32) -> Option<String> {
    let user = find_user(id)?; // None → 提前返回 None
    let email = user.email?; // 没有邮箱也 → None
    let (_, domain) = email.split_once('@')?;
    Some(domain.to_string())
}

#[derive(Debug)]
struct Node {
    value: i32,
    next: Option<Box<Node>>,
}

fn main() {
    println!("=== Option 组合子 ===");

    step(1, "创建与判断");
    let some: Option<i32> = Some(5);
    let none: Option<i32> = None; // None 需要类型标注：编译器不知道是「什么的 None」
    println!("  some = {some:?}, none = {none:?}");
    println!(
        "  is_some = {}, is_none = {}",
        some.is_some(),
        none.is_none()
    );
    println!(
        "  is_some_and(|x| x > 3) = {}（Rust 1.70+）",
        some.is_some_and(|x| x > 3)
    );
    println!("  Option<i32> 不是 i32，不能直接相加：必须先处理 None。");

    step(2, "取出值：unwrap 家族（按安全程度排序）");
    println!("  unwrap_or(0)           = {}", none.unwrap_or(0));
    println!(
        "  unwrap_or_else(|| ..)  = {}（默认值要「现算」时用，惰性）",
        none.unwrap_or_else(|| 40 + 2)
    );
    println!(
        "  unwrap_or_default()    = {}（用 Default::default()）",
        none.unwrap_or_default()
    );
    println!(
        "  expect(\"msg\")          = {}（None 时 panic 并带上你的消息；用于「不可能为 None」的断言）",
        some.expect("some 不可能为 None")
    );
    println!(
        "  unwrap()               = {}（None 时 panic；原型期/测试里用，正式代码尽量避免）",
        some.unwrap()
    );

    step(3, "map / map_or / map_or_else：变换里面的值");
    println!(
        "  Some(5).map(|x| x * 2)           = {:?}",
        some.map(|x| x * 2)
    );
    println!(
        "  None.map(|x| x * 2)              = {:?}",
        none.map(|x| x * 2)
    );
    println!(
        "  Some(5).map_or(0, |x| x * 2)     = {}",
        some.map_or(0, |x| x * 2)
    );
    println!(
        "  None.map_or(-1, |x| x * 2)       = {}",
        none.map_or(-1, |x| x * 2)
    );
    println!("  &str → 长度：{:?}", Some("hello").map(str::len));

    step(4, "and_then（flatMap）：串联「也可能失败」的步骤");
    // 对比 map：闭包返回 Option 时，map 会得到 Option<Option<_>>，and_then 会拍平。
    let parsed: Option<i32> = Some("42").and_then(|s| s.parse().ok());
    println!("  Some(\"42\").and_then(parse)  = {parsed:?}");
    let bad: Option<i32> = Some("x").and_then(|s| s.parse().ok());
    println!("  Some(\"x\").and_then(parse)   = {bad:?}");
    let nested: Option<Option<i32>> = Some("42").map(|s| s.parse().ok());
    println!(
        "  用 map 会得到嵌套：{nested:?}，再 flatten() = {:?}",
        nested.flatten()
    );
    // 链式查找：user → email → 域名
    for id in [1, 2, 3] {
        println!("  email_domain({id}) = {:?}", email_domain(id));
    }

    step(5, "filter / or / or_else / xor / and / zip");
    println!(
        "  Some(4).filter(偶数) = {:?}；Some(5).filter(偶数) = {:?}",
        Some(4).filter(|x| x % 2 == 0),
        Some(5).filter(|x| x % 2 == 0)
    );
    println!(
        "  None.or(Some(9))        = {:?}（左边没有就用右边）",
        none.or(Some(9))
    );
    println!("  Some(1).or(Some(9))     = {:?}", Some(1).or(Some(9)));
    println!(
        "  None.or_else(|| Some(7)) = {:?}（惰性版本）",
        none.or_else(|| Some(7))
    );
    println!(
        "  Some(1).xor(None)       = {:?}；Some(1).xor(Some(2)) = {:?}（恰好一个有值）",
        Some(1).xor(None),
        Some(1).xor(Some(2))
    );
    println!(
        "  Some(1).and(Some(\"x\")) = {:?}（左边有值就取右边）",
        Some(1).and(Some("x"))
    );
    println!(
        "  Some(1).zip(Some('a'))  = {:?}；Some(1).zip(None::<char>) = {:?}",
        Some(1).zip(Some('a')),
        Some(1).zip(None::<char>)
    );
    let (a, b): (Option<i32>, Option<char>) = Some((1, 'z')).unzip();
    println!("  Some((1,'z')).unzip()   = ({a:?}, {b:?})");

    step(6, "ok_or / ok_or_else：Option → Result（以及 transpose）");
    let r: Result<i32, String> = none.ok_or("没有值".to_string());
    println!("  None.ok_or(..)           = {r:?}");
    let r2: Result<i32, String> = some.ok_or_else(|| "不会执行".to_string());
    println!("  Some(5).ok_or_else(..)   = {r2:?}");
    println!(
        "  Result → Option：Ok(3).ok() = {:?}，Err(..).ok() = {:?}",
        Ok::<i32, String>(3).ok(),
        Err::<i32, _>("e").ok()
    );
    // Option<Result<T,E>> ↔ Result<Option<T>,E>：「可选的解析」场景
    let maybe_text: Option<&str> = Some("12");
    let transposed: Result<Option<i32>, _> = maybe_text.map(|s| s.parse::<i32>()).transpose();
    println!("  Some(\"12\").map(parse).transpose() = {transposed:?}");
    let none_text: Option<&str> = None;
    println!(
        "  None 的情况 = {:?}",
        none_text.map(|s| s.parse::<i32>()).transpose()
    );

    step(7, "as_ref / as_mut / as_deref：不消耗 Option，只借用");
    let user = find_user(1).unwrap();
    // user.email.unwrap() 会把 email 搬走（部分移动）；用 as_ref 只借用：
    let len = user.email.as_ref().map(|s| s.len());
    println!(
        "  user.email.as_ref().map(len) = {len:?}，email 仍在：{:?}",
        user.email
    );
    let as_str: Option<&str> = user.email.as_deref(); // Option<String> → Option<&str>
    println!("  as_deref() 得到 Option<&str>：{as_str:?}");
    let mut age = user.age;
    if let Some(a) = age.as_mut() {
        *a += 1; // as_mut：Option<T> → Option<&mut T>
    }
    println!("  as_mut 修改年龄：{age:?}");
    let name_len = Some(&user.name).map(|n| n.len());
    println!(
        "  copied/cloned：Some(&5).copied() = {:?}，{name_len:?}",
        Some(&5).copied()
    );

    step(
        8,
        "take / replace / insert / get_or_insert_with：就地换内容",
    );
    let mut slot = Some(3);
    let taken = slot.take(); // 取走，留下 None
    println!("  take()：taken = {taken:?}，slot = {slot:?}");
    let old = slot.replace(10);
    println!("  replace(10)：old = {old:?}，slot = {slot:?}");
    let mut cache: Option<Vec<i32>> = None;
    cache.get_or_insert_with(Vec::new).push(1); // 没有就现造一个
    cache.get_or_insert_with(Vec::new).push(2);
    println!("  get_or_insert_with：{cache:?}");
    let mut even = Some(4);
    let removed = even.take_if(|x| *x % 2 == 0); // 条件满足才 take（Rust 1.80+）
    println!("  take_if：removed = {removed:?}，even = {even:?}");

    step(9, "常见来源：get / first / find / pop / parse().ok()");
    let v = [10, 20, 30];
    println!(
        "  v.get(1) = {:?}，v.get(10) = {:?}（对比 v[10] 会 panic）",
        v.get(1),
        v.get(10)
    );
    println!(
        "  v.first() = {:?}，v.last() = {:?}，v.iter().find(|&&x| x > 15) = {:?}",
        v.first(),
        v.last(),
        v.iter().find(|&&x| x > 15)
    );
    let mut stack = vec![1, 2];
    println!(
        "  pop = {:?}，{:?}，{:?}",
        stack.pop(),
        stack.pop(),
        stack.pop()
    );
    println!(
        "  \"12\".parse::<i32>().ok() = {:?}；\"x\".parse::<i32>().ok() = {:?}",
        "12".parse::<i32>().ok(),
        "x".parse::<i32>().ok()
    );

    step(10, "Option 是迭代器：可以 flatten / collect");
    let items = [Some(1), None, Some(3)];
    let flat: Vec<i32> = items.iter().flatten().copied().collect(); // 丢掉 None
    println!("  flatten：{flat:?}");
    let all: Option<Vec<i32>> = items.iter().copied().collect(); // 全是 Some 才得到 Some(Vec)
    println!("  collect 成 Option<Vec>：{all:?}（有一个 None 整体就是 None）");
    let all_ok: Option<Vec<i32>> = [Some(1), Some(2)].into_iter().collect();
    println!("  全是 Some：{all_ok:?}");
    let sum: Option<i32> = [Some(1), Some(2)].into_iter().sum();
    println!("  sum 也一样：{sum:?}");

    step(11, "典型应用：链表节点用 Option<Box<Node>>");
    let mut head = Node {
        value: 1,
        next: Some(Box::new(Node {
            value: 2,
            next: Some(Box::new(Node {
                value: 3,
                next: None,
            })),
        })),
    };
    let mut cur = &head;
    print!("  遍历：{}", cur.value);
    while let Some(next) = &cur.next {
        print!(" → {}", next.value);
        cur = next;
    }
    println!();
    // 断开第二个节点之后的部分：take() 把 next 摘下来
    let rest = head.next.as_mut().and_then(|n| n.next.take());
    println!(
        "  断开后：head.next 的 next = {:?}，摘下的尾巴 = {:?}",
        head.next.as_ref().map(|n| n.next.is_none()),
        rest.map(|n| n.value)
    );

    println!("\n=== 结束 ===");
}
