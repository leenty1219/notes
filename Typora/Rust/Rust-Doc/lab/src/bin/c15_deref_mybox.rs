//! # c15_deref_mybox：自己实现 `Deref` / `DerefMut`，看懂 deref 强制转换
//!
//! 运行：`cargo run -p lab --bin c15_deref_mybox`
//!
//! ## 观察什么
//! - 引用与 `Box` 都能用 `*` 解引用；`MyBox` 实现 `Deref` 之后也行，`*y` 其实是 `*(y.deref())`。
//! - 把 `&MyBox<String>` 传给要 `&str` 的函数：编译器沿着 Deref 链自动插入若干次 `.deref()`。
//! - 三条强制转换规则：`&T → &U`（T: Deref）、`&mut T → &mut U`（T: DerefMut）、`&mut T → &U`。
//! - 方法调用的「自动解引用」：`x.method()` 会依次尝试 `T`、`&T`、`&mut T`，再 deref 后重复。
//! - `Deref` 返回的不是值而是引用，所以 `*y` 取值之后默认不会搬走所有权。
//! - 反面教材：用 Deref 模拟继承（Deref polymorphism）为何不推荐。
//!
//! ## 试着改改
//! 1. 删掉 `impl<T> Deref for MyBox<T>`，再写 `*y` → 编译错误 E0614（type `MyBox<i32>` cannot be dereferenced）。
//! 2. 删掉 `impl<T> DerefMut for MyBox<T>`：`*counter += 10` → E0594，`shout(&mut owned)` → E0596（需要 DerefMut）。
//! 3. 把 `hello(&name)` 改成 `hello(name)`（传值）→ E0308：deref 强制转换只作用于引用。
//! 4. 在步骤 7 里删掉 `Dog` 自己的 `speak` 方法，观察 `d.speak()` 改为调到 `Animal::speak`（方法查找沿 Deref 链走）。

use std::ops::{Deref, DerefMut};
use std::rc::Rc;

fn step(n: u32, title: &str) {
    println!("\n── [{n}] {title} ──");
}

/// 教科书里的 MyBox：一个元组结构体，装一个 T（这里没有真的放到堆上，只为演示 Deref）。
struct MyBox<T>(T);

impl<T> MyBox<T> {
    fn new(x: T) -> MyBox<T> {
        MyBox(x)
    }
}

impl<T> Deref for MyBox<T> {
    type Target = T; // 关联类型：解引用之后得到什么类型
    fn deref(&self) -> &T {
        println!("      (deref 被调用)");
        &self.0
    }
}

impl<T> DerefMut for MyBox<T> {
    fn deref_mut(&mut self) -> &mut T {
        println!("      (deref_mut 被调用)");
        &mut self.0
    }
}

fn hello(name: &str) {
    println!("      Hello, {name}!");
}

fn shout(text: &mut String) {
    text.push('!');
}

fn first_item(xs: &[i32]) -> Option<&i32> {
    xs.first()
}

/// 反面教材：用 Deref 假装继承。
struct Animal {
    name: String,
}
impl Animal {
    fn speak(&self) -> String {
        format!("{} 在叫", self.name)
    }
}
struct Dog {
    animal: Animal,
}
impl Deref for Dog {
    type Target = Animal;
    fn deref(&self) -> &Animal {
        &self.animal
    }
}
impl Dog {
    // 同名方法会遮蔽 Animal::speak，和「重写」很像，但没有任何多态：
    // 把 &Dog 传给 fn(&Animal) 时调到的永远是 Animal::speak
    fn speak(&self) -> String {
        format!("{} 汪汪", self.animal.name)
    }
}
fn animal_speak(a: &Animal) -> String {
    a.speak()
}

fn main() {
    step(1, "普通引用 vs Box vs MyBox");
    let x = 5;
    let r = &x;
    let b = Box::new(x);
    let m = MyBox::new(x);
    assert_eq!(5, *r);
    assert_eq!(5, *b);
    println!("    准备执行 *m：");
    assert_eq!(5, *m); // 等价于 *(m.deref())
    println!("    三种 * 都得到 5");
    println!("    手动展开：*(m.deref()) = {}", *(m.deref()));

    step(2, "deref 强制转换：&MyBox<String> → &String → &str");
    let name = MyBox::new(String::from("Rust"));
    println!("    调用 hello(&name)：");
    hello(&name); // 编译器自动：&MyBox<String> → &String（第 1 次 deref）→ &str（String 的 Deref）
    println!("    没有强制转换的话，得手写成：");
    hello(&(*name)[..]); // 先 *name 得 String，再 [..] 切成 str，再 & 取引用

    step(
        3,
        "更长的链：&Rc<Box<String>> → &str，编译期完成，没有运行时开销",
    );
    let deep: Rc<Box<String>> = Rc::new(Box::new(String::from("deep")));
    hello(&deep); // Rc<Box<String>> → Box<String> → String → str，三次 deref
    println!("    deep 的长度 = {}（方法调用同样沿链查找）", deep.len());

    step(4, "可变引用的强制转换：&mut MyBox<String> → &mut String");
    let mut owned = MyBox::new(String::from("hi"));
    shout(&mut owned); // 需要 DerefMut
    shout(&mut owned);
    println!("    结果：{}", *owned);

    step(5, "&mut T → &U：可变引用可以降级为共享引用");
    let mut words = MyBox::new(vec![3, 1, 2]);
    println!("    first_item 接受 &[i32]，给它 &mut MyBox<Vec<i32>>：");
    #[allow(clippy::unnecessary_mut_passed)] // 故意传 &mut：演示「&mut T → &U」这条强制转换规则
    let f = first_item(&mut words); // &mut MyBox<Vec<i32>> → &Vec<i32> → &[i32]
    println!("    {f:?}");
    // 反过来不行：&T 永远不能变成 &mut U，因为那会破坏「共享就不可变」的保证。

    step(6, "DerefMut 让 *m 可以赋值");
    let mut counter = MyBox::new(1);
    *counter += 10;
    *counter *= 2;
    println!("    counter = {}", *counter);

    step(7, "Deref 多态是反模式");
    let d = Dog {
        animal: Animal {
            name: "旺财".into(),
        },
    };
    println!("    d.speak()（Dog 自己的）= {}", d.speak());
    println!("    d.animal.speak()       = {}", d.animal.speak());
    println!(
        "    animal_speak(&d)（强制转换成 &Animal）= {}",
        animal_speak(&d)
    );
    println!("    注意第三行调到了 Animal 的版本：Deref 不是继承，没有虚函数。");
    println!("    社区共识：Deref 只给「智能指针」用；想复用代码用 trait + 组合。");

    step(8, "显式 deref 与 DerefMut 调用");
    let mut text = MyBox::new(String::from("abc"));
    let s: &mut String = text.deref_mut();
    s.push_str("def");
    println!("    text = {}", *text);
    // 注意：*text 得到的是 String 的「位置」，不是搬出来的值。
    // 想拿走里面的值，只能 Box 这种语言内建的类型（或者自己提供 into_inner）。

    println!("\n全部完成");
}
