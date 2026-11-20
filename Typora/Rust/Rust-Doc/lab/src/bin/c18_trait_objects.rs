//! # c18_trait_objects：用 trait 对象实现多态（官方 Screen/Draw 例子）
//!
//! 运行：`cargo run -p lab --bin c18_trait_objects`
//!
//! 观察：
//! - `Vec<Box<dyn Draw>>` 可以装不同类型，只要都实现了 `Draw`。
//! - 动态分派 vs 静态分派：`render_static<T: Draw>` 会为每个 T 生成一份代码（单态化），
//!   `render_dyn(&dyn Draw)` 只有一份代码，通过虚表（vtable）调用。
//! - `&dyn Draw` 是"胖指针"：16 字节（数据指针 + 虚表指针）。
//! - 对象安全（object safety / dyn compatibility）：带泛型方法或返回 `Self` 的 trait 不能做成 `dyn`，
//!   但可以用 `where Self: Sized` 把个别方法排除出去。
//!
//! 试着改改：
//! 1. 给 `Draw` 加 `fn dup(&self) -> Self;`，`Vec<Box<dyn Draw>>` 那行报 E0038。
//! 2. 把 `dup` 改成 `fn dup(&self) -> Self where Self: Sized;`，编译恢复通过。
//! 3. 给 `Screen.components` 装一个没实现 `Draw` 的类型：报 E0277。
//! 4. 把 `Box<dyn Draw>` 换成 `Box<dyn Draw + Send>`，再往里放 `Rc<..>` 之类非 Send 的东西试试。

use std::mem::size_of;

trait Draw {
    fn draw(&self) -> String;
    // 不能 dyn 的方法：用 where Self: Sized 排除，trait 仍然 dyn 兼容
    fn boxed_clone(&self) -> Self
    where
        Self: Sized + Clone,
    {
        self.clone()
    }
}

#[derive(Clone)]
struct Button {
    label: String,
}
#[derive(Clone)]
struct SelectBox {
    options: Vec<String>,
}
struct Label(&'static str);

impl Draw for Button {
    fn draw(&self) -> String {
        format!("[ {} ]", self.label)
    }
}
impl Draw for SelectBox {
    fn draw(&self) -> String {
        format!("<{}>", self.options.join(" | "))
    }
}
impl Draw for Label {
    fn draw(&self) -> String {
        self.0.to_string()
    }
}

struct Screen {
    components: Vec<Box<dyn Draw>>,
}
impl Screen {
    fn run(&self) {
        for c in &self.components {
            println!("  画: {}", c.draw());
        }
    }
}

// 静态分派：每个 T 一份机器码
fn render_static<T: Draw>(t: &T) -> String {
    t.draw()
}
// 动态分派：一份代码，走虚表
fn render_dyn(t: &dyn Draw) -> String {
    t.draw()
}

fn main() {
    println!("== 1. Screen + Draw ==");
    let screen = Screen {
        components: vec![
            Box::new(SelectBox {
                options: vec!["是".into(), "否".into(), "也许".into()],
            }),
            Box::new(Button {
                label: "确定".into(),
            }),
            Box::new(Label("纯文本")),
        ],
    };
    screen.run();

    println!("== 2. 静态 vs 动态分派 ==");
    let b = Button { label: "OK".into() };
    println!("  static: {}", render_static(&b));
    println!("  dyn   : {}", render_dyn(&b));
    println!(
        "  只有具体类型才能用 boxed_clone: {}",
        b.boxed_clone().draw()
    );

    println!("== 3. 胖指针大小 ==");
    println!("  &Button      = {} 字节", size_of::<&Button>());
    println!(
        "  &dyn Draw    = {} 字节 (数据指针 + vtable 指针)",
        size_of::<&dyn Draw>()
    );
    println!("  Box<dyn Draw>= {} 字节", size_of::<Box<dyn Draw>>());
    println!(
        "  &[i32]       = {} 字节 (指针 + 长度，切片也是胖指针)",
        size_of::<&[i32]>()
    );
}
