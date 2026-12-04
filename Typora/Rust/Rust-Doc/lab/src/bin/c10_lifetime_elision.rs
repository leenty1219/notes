//! # c10_lifetime_elision：生命周期省略三条规则（每条都展开成完整写法）
//!
//! 运行：`cargo run -p lab --bin c10_lifetime_elision`
//!
//! 观察：左边“省略写法”和右边“完整写法”编译后完全等价，下面用函数指针类型转换证明这一点。
//!
//! 三条规则（编译器在函数/方法签名上依次应用）：
//! 1. 每个“被省略的输入引用”各得到一个独立生命周期。
//! 2. 如果输入生命周期**恰好只有一个**，它被赋给所有输出。
//! 3. 如果输入里有 `&self` / `&mut self`，self 的生命周期赋给所有输出。
//!
//! ## 试着改改
//! 1. 把 `pick` 改成 `fn pick<'a, 'b>(x: &'a str, y: &'b str) -> &'a str { y }`：`lifetime may not live long enough`。
//! 2. 删掉 `pick_explicit` 里的 `'a`（写成 `fn pick(x: &str, y: &str) -> &str`）：E0106。
//! 3. 把 `get_or_fixed` 改成省略写法 `fn get_or_fixed(&self, other: &str) -> &str`：`lifetime may not live long enough`（返回 other 但输出被绑到了 self）。
//! 4. 在 `trait`/`impl` 头里省略：`impl Iterator for Wrapper<'_>` 合法，但 `impl Wrapper<'_> { fn f() -> &str }` 仍 E0106。

// ---------- 规则 1 + 2：一个输入引用 -> 输出同它 ----------
fn first_word(s: &str) -> &str {
    s.split(' ').next().unwrap_or("")
}
// 等价于：
#[allow(clippy::needless_lifetimes)] // 演示：故意写出省略规则展开后的完整形式
fn first_word_explicit<'a>(s: &'a str) -> &'a str {
    s.split(' ').next().unwrap_or("")
}

// ---------- 规则 1 对输入：每个引用各一个 ----------
fn print_two(a: &str, b: &str) {
    println!("  {a} / {b}");
}
// 等价于：
#[allow(clippy::needless_lifetimes)] // 同上
fn print_two_explicit<'a, 'b>(a: &'a str, b: &'b str) {
    println!("  {a} / {b}");
}

// ---------- 规则 3：&self ----------
struct Holder {
    name: String,
}
impl Holder {
    // 省略写法：规则 3 把输出绑定到 self，other 与输出无关。
    // 完整展开：fn label<'s, 'o>(&'s self, other: &'o str) -> &'s str
    fn label(&self, other: &str) -> &str {
        println!("  （other = {other} 不影响返回值的生命周期）");
        &self.name
    }
    // 如果返回值可能来自 other，省略规则就不够用了（返回 other 会报
    // `lifetime may not live long enough`），必须手写让两者共享 'a：
    fn get_or_fixed<'a>(&'a self, other: &'a str) -> &'a str {
        if self.name.is_empty() {
            other
        } else {
            &self.name
        }
    }
}

// ---------- 省略不了的情形：两个输入引用、无 self ----------
fn pick<'a>(x: &'a str, _y: &str) -> &'a str {
    x
}

// ---------- 输出里藏着的引用也要算 ----------
struct Wrapper<'a>(&'a str);
// Wrapper 带生命周期，不写 <'_> 也能编译（会触发 lint elided_lifetimes_in_paths，默认 allow）。
// 推荐写 Wrapper<'_>，一眼看出里面有借用。
fn inner(w: &Wrapper<'_>) -> usize {
    w.0.len()
}
fn make(s: &str) -> Wrapper<'_> {
    Wrapper(s)
}

// ---------- 'static 默认：常量/静态里的引用 ----------
const GREETING: &str = "你好"; // 等价于 &'static str
static NAMES: [&str; 2] = ["a", "b"]; // 元素 &'static str

// ---------- trait 对象默认生命周期 ----------
// Box<dyn Trait> 在 fn 参数/局部变量里 = Box<dyn Trait + 'static>（因为是 Box 里自有数据）
// &'a dyn Trait = &'a (dyn Trait + 'a)
trait T {}
impl T for u8 {}
fn takes_box(_: Box<dyn T>) {} // dyn T + 'static
fn takes_ref(_: &dyn T) {} // &'a (dyn T + 'a)

fn main() {
    println!("[步骤1] 规则 1+2：省略写法 == 完整写法");
    let s = "hello world";
    println!("  {} == {}", first_word(s), first_word_explicit(s));
    // 类型层面也能证明等价：把两个函数都赋给同一种函数指针类型
    let f1: for<'a> fn(&'a str) -> &'a str = first_word;
    let f2: for<'a> fn(&'a str) -> &'a str = first_word_explicit;
    println!(
        "  两个函数都可以赋给 for<'a> fn(&'a str) -> &'a str：{} {}",
        f1("x y"),
        f2("p q")
    );

    println!("[步骤2] 规则 1：多个输入各自独立");
    print_two("甲", "乙");
    print_two_explicit("丙", "丁");

    println!("[步骤3] 规则 3：&self 方法");
    let h = Holder {
        name: "我是 holder".into(),
    };
    println!("  get_or_fixed = {}", h.get_or_fixed("备用"));
    let h2 = Holder {
        name: String::new(),
    };
    println!("  get_or_fixed(空) = {}", h2.get_or_fixed("备用"));

    println!("  label = {}", h.label("无关"));
    println!("[步骤4] 多个输入无 self：必须手写");
    println!("  pick = {}", pick("甲", "乙"));

    println!("[步骤5] 返回值中的借用写成 '_");
    let w = make("hello");
    println!("  inner = {}", inner(&w));

    println!("[步骤6] 常量 / 静态里的 &str 就是 &'static str");
    println!("  {GREETING} {:?}", NAMES);

    println!("[步骤7] trait 对象的默认生命周期");
    takes_box(Box::new(1u8));
    takes_ref(&2u8);
    println!("  Box<dyn T> 默认 'static；&'a dyn T 默认 + 'a");
    let _ = h.label("x");
}
