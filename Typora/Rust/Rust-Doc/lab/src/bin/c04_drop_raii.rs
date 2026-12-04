//! # c04_drop_raii：Drop 的时机与顺序，RAII 守卫
//!
//! 运行：`cargo run -p lab --bin c04_drop_raii`
//!
//! ## 观察什么
//! - 局部变量按「声明的逆序」被 drop（后进先出）。
//! - 结构体先执行自己的 `Drop::drop`，然后字段按「声明顺序」依次 drop。
//! - `let _ = x();` 立刻 drop，`let _guard = x();` 活到作用域结尾，这是新手常踩的坑。
//! - move 之后，旧变量不会再被 drop（否则就 double free 了）。
//! - panic 展开（unwind）时，栈上的值依然会被 drop——这就是 RAII 能保证「清理一定发生」的原因。
//!
//! ## 试着改改
//! 1. 在步骤 1 里把 `a` `b` `c` 的声明顺序换一下，看 drop 顺序怎么变。
//! 2. 在 `impl Drop for Noisy` 里尝试手动调用 `self.drop()`，或在外面写 `x.drop();` → 编译错误 E0040（不允许显式调用析构方法）。
//! 3. 给 `Noisy` 加上 `#[derive(Clone, Copy)]` → E0184（实现了 Drop 的类型不能是 Copy）。
//! 4. 在步骤 8 把 `let _ = Noisy::new("_")` 改成 `let _keep = ...`，对比 drop 时刻。
//! 5. 试着从一个实现了 Drop 的结构体里「搬出」字段：`let n = holder.first;` → E0509。

use std::mem;

fn step(n: u32, title: &str) {
    println!("\n── 步骤 {n}：{title} ──");
}

/// 一个「会说话」的类型：创建与销毁时打印，让 drop 时机一目了然。
struct Noisy(&'static str);

impl Noisy {
    fn new(name: &'static str) -> Noisy {
        println!("  + 创建 {name}");
        Noisy(name)
    }
}

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("  - 销毁 {}", self.0);
    }
}

/// 结构体：自己的 drop 先跑，然后字段按声明顺序 drop。
struct Holder {
    first: Noisy,
    second: Noisy,
}

impl Drop for Holder {
    fn drop(&mut self) {
        println!(
            "  - Holder 自己的 drop 先执行（此时字段还都在：{} / {}）",
            self.first.0, self.second.0
        );
    }
}

/// RAII 守卫：构造时「进入」，离开作用域时「退出」，不管是正常返回、`?` 提前返回还是 panic。
/// 标准库里的 MutexGuard / File / RefMut 都是这个套路。
struct Guard {
    label: &'static str,
}

impl Guard {
    fn enter(label: &'static str) -> Guard {
        println!("  >> 进入 {label}");
        Guard { label }
    }
}

impl Drop for Guard {
    fn drop(&mut self) {
        println!("  << 离开 {}", self.label);
    }
}

fn early_return(flag: bool) -> &'static str {
    let _g = Guard::enter("early_return");
    if flag {
        return "提前返回"; // 守卫依然会在这里被 drop
    }
    "走到末尾"
}

fn consume(n: Noisy) {
    println!("  [consume] 拿到 {}，函数结束时会 drop 它", n.0);
}

fn main() {
    println!("=== Drop 与 RAII ===");

    step(1, "局部变量逆序销毁（后声明的先销毁）");
    {
        let _a = Noisy::new("a");
        let _b = Noisy::new("b");
        let _c = Noisy::new("c");
        println!("  作用域即将结束……");
    }

    step(2, "结构体：自己的 drop 先，字段按声明顺序");
    {
        let _h = Holder {
            first: Noisy::new("first"),
            second: Noisy::new("second"),
        };
        println!("  作用域即将结束……");
    }

    step(3, "Vec / 数组：元素按下标顺序 drop（和局部变量相反！）");
    {
        let _v = Vec::from([Noisy::new("v0"), Noisy::new("v1"), Noisy::new("v2")]);
        println!("  作用域即将结束……");
    }

    step(
        4,
        "std::mem::drop 提前释放（它就是个空函数，参数按值接收所以被搬进去后立刻销毁）",
    );
    let early = Noisy::new("early");
    println!("  准备提前 drop");
    drop(early);
    println!("  drop 之后，early 不能再用（E0382）");

    step(5, "move：旧变量不再负责 drop，新主人负责");
    let m = Noisy::new("moved");
    consume(m); // 在 consume 结束时销毁
    println!("  回到 main：m 已经被销毁过了，main 结束时不会再销毁一次");

    step(6, "遮蔽（shadowing）不会提前 drop 旧值");
    let x = Noisy::new("x1");
    let x = Noisy::new(if x.0 == "x1" { "x2" } else { "?" });
    println!("  现在名字 x 指向 x2，但 x1 仍然活着（只是叫不出名字），直到作用域结束");
    let _ = &x;

    step(7, "重新赋值：旧值立刻 drop");
    let mut r = Noisy::new("old");
    println!("  r 目前是 {}", r.0);
    r = Noisy::new("new"); // 先构造 new，再销毁 old
    println!("  赋值完成，r = {}", r.0);

    step(8, "`let _ = ...` 与 `let _name = ...` 的天壤之别");
    let _ = Noisy::new("下划线(立刻销毁)"); // `_` 不是变量，值没有绑定到任何东西
    println!("  上一行已经销毁了");
    let _keep = Noisy::new("_keep(活到作用域结束)");
    println!("  上一行还活着");

    step(9, "临时值在语句末尾销毁");
    let len = Noisy::new("临时值").0.len();
    println!("  上一行结束后临时值已销毁；len = {len}");

    step(10, "RAII 守卫：提前 return 也会清理");
    println!("  结果 = {}", early_return(true));
    println!("  结果 = {}", early_return(false));

    step(
        11,
        "panic 展开时也会 drop（用 catch_unwind 接住，不让进程退出）",
    );
    // 暂时静音默认的 panic 输出，避免干扰阅读（演示完恢复）。
    let old_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let result = std::panic::catch_unwind(|| {
        let _g = Guard::enter("会 panic 的区域");
        let _n = Noisy::new("panic 区域里的值");
        panic!("故意 panic");
    });
    std::panic::set_hook(old_hook);
    println!(
        "  catch_unwind 捕获到 panic：{}（上面的 drop 日志证明展开时依然清理了）",
        result.is_err()
    );

    step(
        12,
        "mem::forget：故意「泄漏」——不会执行 drop（安全但通常是坏主意）",
    );
    let leaked = Noisy::new("被遗忘的");
    mem::forget(leaked);
    println!("  forget 之后没有「销毁」输出：泄漏在 Rust 里是「内存安全」的，只是浪费");

    println!("\n=== main 结束：下面是剩余变量的逆序销毁 ===");
}
