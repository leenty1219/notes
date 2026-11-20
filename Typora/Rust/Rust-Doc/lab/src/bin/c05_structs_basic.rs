//! # c05_structs_basic：结构体定义与实例化的全部写法
//!
//! 运行：`cargo run -p lab --bin c05_structs_basic`
//!
//! ## 观察什么
//! - 具名字段结构体、字段初始化简写、结构体更新语法（`..other`）。
//! - 元组结构体（`Color(0,0,0)`）与单元结构体（`struct Marker;`）。
//! - 更新语法会「移动」没有 Copy 的字段：用完 `user1` 之后它被部分移动。
//! - 结构体里存 `String`（拥有）而不是 `&str`（借用，需要生命周期）。
//! - 整个结构体必须 `mut` 才能改字段，没有「只让某个字段可变」的语法。
//!
//! ## 试着改改
//! 1. 在步骤 1 里去掉 `let mut` 的 `mut`，再 `user.email = ...` → E0594（cannot assign to field of immutable binding）。
//! 2. 创建 `User` 时漏写一个字段 → E0063（missing field）。
//! 3. 步骤 3：更新语法之后继续使用 `user1.username`（它被搬走了）→ E0382；但用 `user1.active`（bool，Copy）仍可。
//! 4. 把 `User` 的 `username: String` 改成 `&str` 且不写生命周期 → E0106（missing lifetime specifier）。
//! 5. 步骤 4：把 `let Color(r, g, b) = black;` 改成 `let (r, g, b) = black;` → E0308（元组结构体不是元组）。

fn step(n: u32, title: &str) {
    println!("\n── 步骤 {n}：{title} ──");
}

#[derive(Debug)]
struct User {
    active: bool,
    username: String,
    email: String,
    sign_in_count: u64,
}

/// 构造函数惯例：函数参数与字段同名时可以用「字段初始化简写」。
fn build_user(email: String, username: String) -> User {
    User {
        active: true,
        username, // 等价于 username: username
        email,
        sign_in_count: 1,
    }
}

// 元组结构体：有名字的元组。Color 和 Point 即使字段类型相同也是不同类型。
#[derive(Debug, Clone, Copy)]
struct Color(u8, u8, u8);
#[derive(Debug, Clone, Copy)]
struct Point3(i32, i32, i32);

/// 单元结构体：没有字段，大小为 0，常用来「只要一个类型来挂 trait」。
#[derive(Debug, Default)]
struct Marker;

trait Greet {
    fn hi(&self) -> String;
}
impl Greet for Marker {
    fn hi(&self) -> String {
        "我是 Marker：零大小，只用来实现 trait".to_string()
    }
}

/// 嵌套的结构体：字段也可以是别的结构体。
#[derive(Debug)]
struct Team {
    name: String,
    leader: User,
    colors: (Color, Color),
}

fn main() {
    println!("=== 结构体基础 ===");

    step(1, "定义与实例化；字段赋值；整个实例必须 mut");
    let mut user = User {
        active: true,
        username: String::from("someusername123"),
        email: String::from("someone@example.com"),
        sign_in_count: 1,
    };
    println!("  用点号读字段：{}", user.email);
    user.email = String::from("anotheremail@example.com");
    println!("  修改后：{}，登录次数 {}", user.email, user.sign_in_count);
    // 字段顺序可以任意，但必须写全（想省略请用 Default / 更新语法）
    println!("  整个结构体 Debug：{user:?}");

    step(2, "字段初始化简写（field init shorthand）");
    let u = build_user("a@b.com".to_string(), "老王".to_string());
    println!("  {u:?}");
    // 变量名和字段名一致时，Point { x, y } 就够了——这是 Rust 里非常高频的写法
    let x = 1;
    let y = 2;
    #[derive(Debug)]
    struct P {
        x: i32,
        y: i32,
    }
    let pt = P { x, y };
    println!("  {pt:?}，x + y = {}", pt.x + pt.y);

    step(3, "结构体更新语法（struct update syntax）：..other");
    let user1 = User {
        active: true,
        username: "u1".into(),
        email: "u1@x.com".into(),
        sign_in_count: 1,
    };
    let user2 = User {
        email: "u2@x.com".to_string(), // 显式给的字段优先
        ..user1 // 其余字段从 user1 拿——注意：这是「移动」，username 的所有权被搬走了
    };
    println!("  user2 = {user2:?}");
    // println!("{}", user1.username); // ← E0382：username 已被搬进 user2
    println!("  user1.active 仍可用（bool 是 Copy）：{}", user1.active);
    println!(
        "  user1.email 仍可用（我们没从它那里拿 email，user2 用的是自己的）：{}",
        user1.email
    );
    // 只要 ..base 实际取到的字段全是 Copy，base 就依然完整可用：
    let user3 = User {
        username: "u3".into(),
        email: "u3@x.com".into(),
        ..user1
    };
    println!(
        "  user3 = {user3:?}（这次只从 user1 拿了 active、sign_in_count，两个都是 Copy，所以没有再搬走任何东西）"
    );
    let fresh = User {
        active: false,
        username: "f".into(),
        email: "f@x.com".into(),
        sign_in_count: 7,
    };
    let _copy_only = User {
        username: "g".into(),
        email: "g@x.com".into(),
        ..fresh
    };
    println!("  fresh 没有任何字段被搬走，仍可整体使用：{fresh:?}");

    step(4, "元组结构体（tuple struct）");
    let black = Color(0, 0, 0);
    let origin = Point3(0, 0, 0);
    println!("  black = {black:?}, origin = {origin:?}");
    println!(
        "  按下标访问：black.0 = {}, origin = ({}, {}, {})",
        black.0, origin.0, origin.1, origin.2
    );
    let Color(r, g, b) = black; // 解构也要带上名字
    println!("  解构：r={r} g={g} b={b}");
    // fn paint(c: Color) {} ; paint(origin);  // ← E0308：Point3 不是 Color，即使内部形状相同

    step(5, "单元结构体（unit-like struct）：零大小");
    let m = Marker;
    println!("  size_of::<Marker>() = {} 字节", size_of::<Marker>());
    println!("  {}", m.hi());
    println!(
        "  常见用途：类型状态模式的标记（Open/Closed）、实现 trait 的载体、PhantomData 周围的占位"
    );

    step(6, "嵌套 + 解构");
    let team = Team {
        name: "A 队".into(),
        leader: build_user("lead@x.com".into(), "队长".into()),
        colors: (Color(255, 0, 0), Color(0, 0, 255)),
    };
    println!(
        "  队长邮箱 {}，队伍颜色 {:?}",
        team.leader.email, team.colors
    );
    let Team {
        name,
        leader: User { username, .. },
        ..
    } = team; // 结构体模式；.. 忽略其余字段
    println!("  解构得到 name = {name}, username = {username}");

    step(7, "结构体里的所有权：为什么用 String 而不是 &str");
    println!("  String 字段：结构体拥有数据，数据和结构体同生共死。");
    println!(
        "  &str 字段：结构体只是借用，必须写生命周期 struct Foo<'a> {{ s: &'a str }}，见 ch10-lifetimes.md"
    );
    println!("  初学阶段：让结构体拥有它的数据，除非你确实在做「解析器视图」之类的零拷贝设计。");

    println!("\n=== 结束 ===");
}
