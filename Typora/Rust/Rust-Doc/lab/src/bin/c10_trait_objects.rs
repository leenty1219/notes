//! # c10_trait_objects：dyn Trait、对象安全(dyn 兼容)、as_any 向下转型、`dyn Trait + Send`
//!
//! 运行：`cargo run -p lab --bin c10_trait_objects`
//!
//! 观察：`Box<dyn T>`、`&dyn T`、`Rc<dyn T>` 都能装异构对象；`where Self: Sized` 让一个方法“躲开”对象安全限制。
//!
//! ## 试着改改
//! 1. 给 `Animal` 加 `fn boxed_clone(&self) -> Self;`（不带 `where Self: Sized`）：E0038（trait 不是 dyn 兼容的）。
//! 2. 给 `Animal` 加 `fn generic<T>(&self, t: T);`：E0038（泛型方法无法放进 vtable）。
//! 3. 把 `Box<dyn Animal + Send>` 里放入含 `Rc` 字段的类型：E0277（`Rc` cannot be sent between threads safely）。
//! 4. 在 `zoo` 的元素上直接写 `a.downcast_ref::<Dog>()`（不经过 `as_any()`）：E0599。
//!

use std::any::Any;
use std::collections::HashMap;
use std::fmt::Debug;
use std::rc::Rc;

trait Animal: Debug {
    fn name(&self) -> String;
    fn speak(&self) -> String {
        format!("{}：……", self.name())
    }

    /// as_any 模式：让 trait 对象能“还原”成具体类型。
    fn as_any(&self) -> &dyn Any;

    /// `where Self: Sized`：这个方法不进入 vtable，所以 trait 仍然对象安全；
    /// 代价是只能在具体类型上调用，不能通过 dyn Animal 调用。
    fn into_name(self) -> String
    where
        Self: Sized,
    {
        self.name()
    }

    /// 泛型方法同理：必须加 where Self: Sized 才不破坏对象安全。
    fn with_prefix<P: Display2>(&self, p: P) -> String
    where
        Self: Sized,
    {
        format!("{}{}", p.show(), self.name())
    }
}

trait Display2 {
    fn show(&self) -> String;
}
impl Display2 for &str {
    fn show(&self) -> String {
        self.to_string()
    }
}

#[derive(Debug)]
struct Dog {
    nickname: String,
}
#[derive(Debug)]
struct Cat;

impl Animal for Dog {
    fn name(&self) -> String {
        self.nickname.clone()
    }
    fn speak(&self) -> String {
        format!("{}：汪！", self.name())
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}
impl Animal for Cat {
    fn name(&self) -> String {
        "猫".into()
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// `&dyn Animal`：借用，不拥有。
fn greet(a: &dyn Animal) {
    println!("  greet -> {}", a.speak());
}

/// 对比：泛型版本。T 是具体类型 -> 静态分发，也可以是 ?Sized 的 dyn。
fn greet_generic<T: Animal + ?Sized>(a: &T) {
    println!("  greet_generic -> {}", a.speak());
}

fn main() {
    println!("[步骤1] Box<dyn Trait>：异构集合");
    let zoo: Vec<Box<dyn Animal>> = vec![
        Box::new(Dog {
            nickname: "旺财".into(),
        }),
        Box::new(Cat),
    ];
    for a in &zoo {
        println!("  {:?} => {}", a, a.speak());
    }

    println!("[步骤2] &dyn Trait 与泛型 ?Sized");
    let d = Dog {
        nickname: "小黑".into(),
    };
    greet(&d); // &Dog 自动 unsize 为 &dyn Animal
    greet_generic(&d);
    greet_generic(zoo[1].as_ref()); // T = dyn Animal

    println!("[步骤3] Rc<dyn Trait>：共享所有权的 trait 对象");
    let shared: Rc<dyn Animal> = Rc::new(Cat);
    let s2 = Rc::clone(&shared);
    println!(
        "  强引用计数 = {}, speak = {}",
        Rc::strong_count(&shared),
        s2.speak()
    );

    println!("[步骤4] where Self: Sized 的方法只能用于具体类型");
    println!("  with_prefix = {}", d.with_prefix("🐶 "));
    println!("  into_name   = {}", d.into_name());
    // zoo[0].into_name(); // 取消注释：E0277/E0161 —— dyn Animal 不是 Sized

    println!("[步骤5] as_any 向下转型（downcast）");
    for a in &zoo {
        if let Some(dog) = a.as_any().downcast_ref::<Dog>() {
            println!("  这是狗，昵称 = {}", dog.nickname);
        } else if a.as_any().is::<Cat>() {
            println!("  这是猫");
        }
    }

    println!("[步骤6] dyn Trait + Send：可以跨线程");
    let boxed: Box<dyn Animal + Send> = Box::new(Dog {
        nickname: "线程狗".into(),
    });
    let handle = std::thread::spawn(move || boxed.speak());
    println!("  子线程说：{}", handle.join().unwrap());

    println!("[步骤7] 用 HashMap 做一个“命令注册表”：Box<dyn Fn>");
    let mut cmds: HashMap<&str, Box<dyn Fn(i32) -> i32>> = HashMap::new();
    cmds.insert("double", Box::new(|x| x * 2));
    let k = 100;
    cmds.insert("add_k", Box::new(move |x| x + k));
    let mut names: Vec<_> = cmds.keys().copied().collect();
    names.sort();
    for n in names {
        println!("  {n}(7) = {}", cmds[n](7));
    }
}
