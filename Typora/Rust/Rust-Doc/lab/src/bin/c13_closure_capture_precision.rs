//! # c13_closure_capture_precision：边界情况——闭包到底捕获了“哪一部分”
//!
//! 运行：`cargo run -p lab --bin c13_closure_capture_precision`
//!
//! 背景：Rust 2021 起（本仓库是 2024 edition），闭包按“路径”捕获，不再整变量捕获。
//! 也就是说闭包里只用了 `p.name`，就只借用/移动 `p.name`，`p.age` 照常可用。
//!
//! 观察：
//! - 步骤 1：闭包可变借用 `p.name`，同时外面还能读写 `p.age`（disjoint field capture）。
//! - 步骤 2：`move` 闭包只移走用到的字段（部分移动），其余字段留在原结构体里。
//! - 步骤 3：通过 `Drop` 打印看“谁被 move 进闭包、谁留在原地”，以及何时 drop。
//! - 步骤 4：通过方法 `p.name()` 访问会借用整个 `p`，精度退化（对比）。
//! - 步骤 5：`Box`/引用的解引用路径也能被精确捕获；`let _ = x;` 不会触发捕获。
//! - 步骤 6：Copy 字段在 `move` 闭包里是拷贝；非 Copy 字段是移动。
//!
//! ## 试着改改
//! 1. 步骤 4：取消 `p.age += 1;` 那行的注释：E0506（闭包 `read_name` 通过 `p.name()` 借用了整个 `p`，不能给 `p.age` 赋值）。
//! 2. 步骤 2：在 `move` 闭包定义之后使用 `p.name`：E0382（部分移动）；而使用 `p.age`（Copy）仍然合法。
//! 3. 步骤 2：尝试把整个 `p` 传给函数：E0382（`p` 已被部分移动，不能整体使用）。
//! 4. 把步骤 3 中的 `Noisy` 的 `Drop` 实现去掉，观察输出里不再有 drop 日志，说明 Drop 才是观测手段。

struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("    [drop] {}", self.0);
    }
}

struct Person {
    name: String,
    age: u32,
    pets: Vec<String>,
}

impl Person {
    fn name(&self) -> &str {
        &self.name
    }
}

fn step1_disjoint_borrow() {
    println!("== 步骤 1: 只借用用到的字段 ==");
    let mut p = Person {
        name: "Alice".into(),
        age: 30,
        pets: vec!["猫".into()],
    };

    // 闭包只用 p.name，所以只可变借用 p.name（而不是整个 p）。
    let mut rename = |new: &str| p.name = new.to_string();

    // 在闭包存活期间，仍然可以读写 p 的其他字段：
    p.age += 1;
    p.pets.push("狗".into());
    println!(
        "  闭包存活期间，外面改了 age = {}，pets = {:?}",
        p.age, p.pets
    );

    rename("Bob");
    println!("  调用闭包后 name = {}", p.name);
    // 在 Rust 2018 及更早，上面 `p.age += 1` 会 E0503/E0506：整个 p 被闭包借走了。
}

fn step2_partial_move() {
    println!("\n== 步骤 2: move 闭包只移走用到的字段 ==");
    let p = Person {
        name: "Carol".into(),
        age: 41,
        pets: vec!["鱼".into()],
    };

    // move 闭包只用到 p.name => 只有 name 被移进闭包
    let greet = move || format!("我是 {}", p.name);
    println!("  {}", greet());

    // p.age 是 Copy，p.pets 根本没被闭包碰过，二者仍然可用：
    println!("  闭包外依然可以访问 age = {}，pets = {:?}", p.age, p.pets);
    // println!("{}", p.name); // 取消注释 => E0382: borrow of moved value: `p.name`
    // let q = p;              // 取消注释 => E0382: use of partially moved value: `p`
}

fn step3_drop_order() {
    println!("\n== 步骤 3: 用 Drop 观察部分移动 ==");
    struct Pair {
        a: Noisy,
        b: Noisy,
    }
    let pair = Pair {
        a: Noisy("a（会被 move 进闭包）"),
        b: Noisy("b（留在 pair 里）"),
    };
    {
        let c = move || {
            let _keep = &pair.a; // 只用到 pair.a；注意要“真的使用”，下一节说明 let _ 的陷阱
            println!("    闭包执行：持有 a");
        };
        c();
        println!("  闭包 c 离开作用域前……");
    } // c 在这里被 drop：a 随之 drop；b 仍在 pair 里
    println!("  闭包已经 drop；此时 pair.b 还活着，函数结束时才 drop");
    let _ = &pair.b;
}

fn step4_method_call_coarse() {
    println!("\n== 步骤 4: 通过方法访问会借用整个结构体 ==");
    let mut p = Person {
        name: "Dave".into(),
        age: 20,
        pets: vec![],
    };

    // 闭包里写 p.name() —— 方法的 &self 是整个 p，所以闭包借用的是 &p。
    let read_name = || p.name().len();
    // p.age += 1; // 取消注释 => E0506：p 已被闭包（不可变）借用着，不能赋值
    println!("  name 长度 = {}", read_name());
    // 闭包不再使用后，借用结束，就可以改了：
    p.age += 1;
    println!("  闭包用完后 age = {}", p.age);
    println!("  经验：想让借用更精确，闭包里直接写字段 `p.name`，别调用 `&self` 方法");
}

fn step5_deref_paths_and_underscore() {
    println!("\n== 步骤 5: 解引用路径 & `let _ = x` ==");
    let mut boxed = Box::new((String::from("左"), String::from("右")));
    // 通过 Box 解引用访问元组字段：只借用 boxed.0
    let mut push_left = || boxed.0.push('!');
    // boxed.1 依然可以单独使用（Box 是编译器内置特殊对待的智能指针）
    println!("  闭包存活时读 boxed.1 = {}", boxed.1);
    push_left();
    println!("  boxed = {boxed:?}");

    // `let _ = x;` 不会读取 x，因此不会让闭包捕获 x（2021+）：
    let s = String::from("没被捕获");
    let c = || {
        let _ = &s; // 有 & 才是真正的借用使用
    };
    c();
    let unused_capture = move || {
        let _ = s; // 通配符 _ 不绑定 => 不移动 s => 闭包不捕获 s
    };
    unused_capture();
    println!("  `let _ = s` 没有移动 s，所以这里仍能用: {s}");
}

fn step6_copy_vs_move_fields() {
    println!("\n== 步骤 6: move 闭包里 Copy 字段拷贝、非 Copy 字段移动 ==");
    let mut p = Person {
        name: "Eve".into(),
        age: 50,
        pets: vec![],
    };
    let mut birthday = move || {
        p.age += 1; // 闭包里自己的那份 age
        p.age
    };
    println!("  闭包里: {}", birthday());
    println!("  闭包里: {}", birthday());
    println!(
        "  外面的 age 仍是 {}（拷贝），name 也没动: {}",
        p.age, p.name
    );
    p.age = 0;
    println!("  外面改成 {} 不影响闭包: {}", p.age, birthday());
}

fn main() {
    step1_disjoint_borrow();
    step2_partial_move();
    step3_drop_order();
    step4_method_call_coarse();
    step5_deref_paths_and_underscore();
    step6_copy_vs_move_fields();
}
