//! # c15_pin_cow_brief：`Cow<'a, str>`（写时克隆）与 `Pin` 速览
//!
//! 运行：`cargo run -p lab --bin c15_pin_cow_brief`
//!
//! ## 观察什么
//! - `Cow`（Clone on Write）：返回类型既可能是「借来的」也可能是「新分配的」。输入不需要修改时零分配，需要修改才分配。
//! - 通过 `matches!(c, Cow::Borrowed(_))` 观察是否真的没有分配。
//! - `to_mut()` 首次调用才克隆；`into_owned()` 拿到拥有版本。
//! - 函数签名里用 `impl Into<Cow<'a, str>>` 同时接受 `&str` 与 `String`。
//! - `Pin<Box<T>>`：承诺「这个值不会再被移动」，自引用结构与 `async` 状态机需要它；
//!   `Unpin` 是「我无所谓是否被移动」的自动 trait（`i32`、`String` 等几乎所有类型都是 `Unpin`）。
//! - 本程序只给出最小直觉：自引用结构的地址在移动后失效；`Pin` 把「禁止移动」变成类型系统里的约束。详见 `ch17-async.md`。
//!
//! ## 试着改改
//! 1. 把 `normalize` 的输入改成 `"already-clean"`，确认是 `Borrowed`；改成含空格的串，确认变成 `Owned`。
//! 2. 在步骤 4 里加一行 `let mut s = SelfRef { data: String::new(), ptr: std::ptr::null(), _pin: PhantomPinned }; let _ = Pin::new(&mut s);`
//!    → E0277（`PhantomPinned` cannot be unpinned）；删掉 `_pin` 字段后同样的写法就能编译。
//! 3. 写一个 `fn replace(mut p: Pin<&mut SelfRef>, other: SelfRef) { *p = other; }` → E0594（`Pin<&mut SelfRef>` 没有 DerefMut，因为 `SelfRef` 是 `!Unpin`）。
//! 4. 把 `normalize` 的返回类型改成 `String`（总是 `to_string()`），思考：每次调用都要分配，成本差多少？

use std::borrow::Cow;
use std::marker::PhantomPinned;
use std::pin::Pin;

fn step(n: u32, title: &str) {
    println!("\n── [{n}] {title} ──");
}

/// 把空格换成下划线。没有空格时，原样借用，一次分配都没有。
fn normalize(input: &str) -> Cow<'_, str> {
    if input.contains(' ') {
        Cow::Owned(input.replace(' ', "_")) // 需要修改：才分配
    } else {
        Cow::Borrowed(input) // 不需要修改：零成本
    }
}

#[allow(clippy::ptr_arg)] // 这里就是要看 Cow 是 Borrowed 还是 Owned，不能退化成 &str
fn describe(c: &Cow<'_, str>) -> &'static str {
    match c {
        Cow::Borrowed(_) => "Borrowed（零分配）",
        Cow::Owned(_) => "Owned（分配了新 String）",
    }
}

/// 构造函数：同时接受 &str 和 String，不需要调用方先转成 String
struct Label<'a> {
    text: Cow<'a, str>,
}
impl<'a> Label<'a> {
    fn new(text: impl Into<Cow<'a, str>>) -> Self {
        Label { text: text.into() }
    }
}

/// 一个自引用结构：`ptr` 指向同一个结构里的 `data`。
/// 一旦这个值被移动，`ptr` 就会指向旧地址。所以必须 Pin 住。
struct SelfRef {
    data: String,
    ptr: *const String,
    _pin: PhantomPinned, // 让类型变成 !Unpin
}

impl SelfRef {
    fn new(text: &str) -> Pin<Box<SelfRef>> {
        let mut boxed = Box::pin(SelfRef {
            data: text.to_string(),
            ptr: std::ptr::null(),
            _pin: PhantomPinned,
        });
        let ptr: *const String = &boxed.data;
        // SAFETY: 我们只修改 ptr 字段，不移动整个结构体
        unsafe {
            boxed.as_mut().get_unchecked_mut().ptr = ptr;
        }
        boxed
    }

    fn via_ptr(self: Pin<&Self>) -> &str {
        // SAFETY: ptr 在 new 里指向 self.data，而 Pin 保证 self 此后不会被移动
        unsafe { &*self.ptr }
    }
}

fn main() {
    step(1, "Cow：不需要修改时不分配");
    let clean = normalize("already_clean");
    let dirty = normalize("needs some cleaning");
    println!("    clean = {clean:?} → {}", describe(&clean));
    println!("    dirty = {dirty:?} → {}", describe(&dirty));
    println!(
        "    matches!(clean, Cow::Borrowed(_)) = {}",
        matches!(clean, Cow::Borrowed(_))
    );
    println!(
        "    两者都可以当 &str 用：长度 {} 和 {}",
        clean.len(),
        dirty.len()
    );

    step(2, "to_mut()（首次写才克隆）、into_owned()");
    let mut c = Cow::Borrowed("hello");
    println!("    to_mut 之前：{}", describe(&c));
    c.to_mut().push_str(", world"); // 此刻才分配，变成 Owned
    println!("    to_mut 并追加之后：{c:?} → {}", describe(&c));
    c.to_mut().push('!'); // 已经是 Owned，直接改，不再克隆
    let owned: String = c.into_owned(); // 拿到 String（如果本来是 Owned，则零成本）
    println!("    into_owned = {owned:?}");

    step(3, "impl Into<Cow<str>>：&str 与 String 都能传");
    let a = Label::new("字面量"); // &'static str → Borrowed
    let b = Label::new(String::from("动态字符串")); // String → Owned
    println!("    a：{}，b：{}", describe(&a.text), describe(&b.text));

    step(4, "Pin：自引用结构为什么不能被移动");
    let pinned = SelfRef::new("我自己指着自己");
    println!("    通过 ptr 读到：{}", pinned.as_ref().via_ptr());
    println!("    Pin<Box<T>> 的 Box 保证数据地址不变，所以 ptr 永远有效。");
    // 如果 SelfRef 是 Unpin（没有 PhantomPinned），Pin 就没有约束力：可以随时 Pin::into_inner 拿出来再移动。
    println!("    i32 / String / Vec 等几乎所有类型都自动实现 Unpin：Pin 对它们是空操作。");
    let mut x = 5;
    let p = Pin::new(&mut x); // i32: Unpin，可以安全地用 Pin::new
    println!("    Pin::new(&mut 5) 之后读取：{}", *p);
    println!(
        "    PhantomPinned 让类型变成 !Unpin：想对它用 Pin::new 会编译失败（E0277），只能用 Box::pin / pin! 宏。"
    );
    println!(
        "    async fn 生成的 Future 就是这种自引用状态机，所以 poll 的签名是 self: Pin<&mut Self>。见 ch17-async.md。"
    );

    println!("\n全部完成");
}
