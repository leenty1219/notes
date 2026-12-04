//! # c15_drop_order：Drop 的完整规则：顺序、时机、提前释放、forget、panic
//!
//! 运行：`cargo run -p lab --bin c15_drop_order`
//!
//! ## 观察什么
//! - 局部变量按声明的**逆序**释放；结构体字段按声明**顺序**释放（且先跑结构体自己的 `Drop::drop`）。
//! - `Vec` / 数组 / 元组的元素按顺序（从前到后）释放。
//! - 临时值在「语句末尾的分号」处释放；`let _ = expr` 立刻释放，`let _x = expr` 活到作用域结束。
//! - 遮蔽（shadowing）不会释放旧值，旧值仍活到作用域结束。
//! - 赋值 `x = new` 会立刻释放旧值。
//! - edition 2024：块尾表达式（tail expression）里的临时值，在局部变量**之前**释放（2021 是之后）。
//! - `std::mem::drop(x)` 提前释放；移动出去的值不会被重复释放；部分移动只释放剩下的字段。
//! - `mem::forget` 是安全的，泄漏不算 UB；`ManuallyDrop` 手动控制是否执行析构。
//! - panic 展开时，已经创建的局部变量依然按顺序 drop（用 `catch_unwind` 捕获观察）。
//!
//! ## 试着改改
//! 1. 在步骤 1 里调换 `a`、`b`、`c` 的声明顺序，预测 drop 顺序再运行验证。
//! 2. 在步骤 2 的块里最后一行加 `_h.a.drop();` → E0040（不允许显式调用析构方法；想提前释放请 `drop(_h)` 整个值）。
//! 3. 给 `Noisy` 加 `#[derive(Clone, Copy)]` → E0184（实现了 Drop 的类型不能 Copy）。
//! 4. 在 `Cargo.toml` 里（只在本地实验，别提交）设置 `[profile.dev] panic = "abort"`，再运行步骤 11：panic 之后不再有 drop 输出。
//! 5. 把步骤 6 的 `mem::forget(x)` 换成 `let _ = x;`，对比输出。

use std::cell::RefCell;
use std::mem::{self, ManuallyDrop};
use std::panic::{self, AssertUnwindSafe};

fn step(n: u32, title: &str) {
    println!("\n── [{n}] {title} ──");
}

struct Noisy(&'static str);

impl Noisy {
    fn new(name: &'static str) -> Noisy {
        println!("    + 创建 {name}");
        Noisy(name)
    }
    fn name(&self) -> &'static str {
        self.0
    }
}

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("    - 销毁 {}", self.0);
    }
}

/// 结构体字段顺序：a 先于 b 先于 c。结构体自己的 Drop 在字段之前。
struct Holder {
    a: Noisy,
    b: Noisy,
    c: Noisy,
}
impl Drop for Holder {
    fn drop(&mut self) {
        println!(
            "    - Holder::drop（字段都还活着：{} {} {}）",
            self.a.0, self.b.0, self.c.0
        );
    }
}

/// 没有自己的 Drop，只有字段：同样按字段声明顺序。
struct PlainPair {
    _first: Noisy,
    _second: Noisy,
}

fn make(name: &'static str) -> Noisy {
    Noisy::new(name)
}

/// 返回块尾表达式，里面产生一个临时 Noisy，观察它与局部变量 drop 的先后。
fn tail_temp_demo() -> usize {
    let _local = Noisy::new("tail_demo 局部变量");
    make("tail 里的临时值").name().len() // 临时值的 drop 时机：edition 2024 = 在 _local 之前
}

#[allow(clippy::useless_vec)] // 演示 Vec 元素的 drop 顺序，所以故意用 Vec 而不是数组
fn main() {
    step(1, "局部变量：逆序 drop（后进先出）");
    {
        let _a = Noisy::new("a");
        let _b = Noisy::new("b");
        let _c = Noisy::new("c");
        println!("    作用域结束前");
    }

    step(2, "结构体：自己的 drop 先，然后字段按声明顺序");
    {
        let _h = Holder {
            a: Noisy::new("h.a"),
            b: Noisy::new("h.b"),
            c: Noisy::new("h.c"),
        };
    }

    step(3, "没有自己 Drop 的结构体 / 元组 / Vec：从前到后");
    {
        let _p = PlainPair {
            _first: Noisy::new("pair.first"),
            _second: Noisy::new("pair.second"),
        };
        let _t = (Noisy::new("tuple.0"), Noisy::new("tuple.1"));
        let _v = vec![
            Noisy::new("vec[0]"),
            Noisy::new("vec[1]"),
            Noisy::new("vec[2]"),
        ];
        println!("    （注意 _p、_t、_v 之间是逆序，内部是正序）");
    }

    step(4, "临时值与 let _ / let _x");
    {
        println!("    语句 `make(\"临时\");`：");
        make("临时"); // 分号处立刻 drop
        println!("    语句 `let _ = make(\"下划线\");`：");
        let _ = make("下划线"); // 通配符模式不绑定，立刻 drop
        println!("    语句 `let _x = make(\"具名下划线\");`：");
        let _x = make("具名下划线"); // 绑定到了 _x，活到作用域末尾
        println!("    一条语句里的多个临时值，在分号处按创建的逆序 drop：");
        println!(
            "    名字长度之和 = {}",
            make("t1").name().len() + make("t2").name().len()
        );
        println!("    （上面 println! 先输出，再在分号处 drop t2、t1）");
        println!("    块结束，_x 将被 drop");
    }

    step(5, "遮蔽 (shadowing) 不会 drop；赋值会立刻 drop 旧值");
    {
        let x = Noisy::new("x(旧)");
        let old_name = x.name(); // 遮蔽之后旧 x 就叫不到名字了，先记下来
        let x = Noisy::new("x(新，遮蔽)");
        println!("    旧 x 的名字是 {old_name}");
        println!("    遮蔽之后旧 x 仍然活着，只是名字被占用");
        let mut y = Noisy::new("y(旧)");
        println!("    准备赋值 y = ...（此时 y 还是 {}）", y.name());
        y = Noisy::new("y(新)");
        println!("    赋值完成：旧值已经被 drop（上面出现了 drop y(旧)）");
        let _ = (&x, &y);
        println!("    块结束：先 y(新)，再 x(新)，再 x(旧)（逆序）");
    }

    step(6, "提前释放：mem::drop，以及 forget 与 ManuallyDrop");
    {
        let early = Noisy::new("early");
        println!("    调用 drop(early)");
        drop(early); // 就是一个什么都不做的函数 fn drop<T>(_x: T) {}，参数离开作用域时 drop
        println!("    drop 之后 early 不能再用（已移动）");

        let leaked = Noisy::new("被 forget 的（永远不会打印销毁）");
        mem::forget(leaked); // 安全：只是「不再运行析构」，会泄漏

        let mut md = ManuallyDrop::new(Noisy::new("ManuallyDrop 的"));
        println!("    ManuallyDrop 自动解引用：{}", md.name());
        println!("    手动 drop 它（unsafe，只能做一次）：");
        unsafe { ManuallyDrop::drop(&mut md) };
        println!("    之后 md 离开作用域，什么也不会发生");
    }

    step(7, "移动：值只会被 drop 一次（在最终所有者那里）");
    {
        let a = Noisy::new("moved");
        let boxed = Box::new(a); // 移动进 Box，a 不再负责
        println!("    移动完成，a 已失效");
        let v = vec![*boxed]; // 再从 Box 里搬出来放进 Vec
        println!("    搬进 Vec：{}", v.len());
        println!("    块结束，只会看到一次销毁");
    }

    step(8, "部分移动：移出一个字段，只 drop 剩下的");
    {
        // 部分移动只能出现在没有 Drop 实现的结构体上（否则 E0509）
        let pair = PlainPair {
            _first: Noisy::new("partial.first"),
            _second: Noisy::new("partial.second"),
        };
        let taken = pair._first; // 搬出 _first
        println!("    搬走 _first 后，pair 只剩 _second 会在作用域结束时 drop");
        drop(taken);
        println!("    taken 已被提前 drop");
    }

    step(9, "mem::take / replace / swap：不用 Option 也能「拿走」");
    {
        let mut slot = Noisy::new("slot 里原来的");
        let old = mem::replace(&mut slot, Noisy::new("slot 里换进去的"));
        println!(
            "    replace 返回旧值 {}，slot 现在是 {}",
            old.name(),
            slot.name()
        );
        let mut a = Noisy::new("swap-a");
        let mut b = Noisy::new("swap-b");
        mem::swap(&mut a, &mut b);
        println!("    swap 之后 a = {}，b = {}", a.name(), b.name());
        let mut words = vec![String::from("x"), String::from("y")];
        let taken = mem::take(&mut words); // 留下 Default::default()，即空 Vec
        println!("    take 之后原来的 = {words:?}，拿到的 = {taken:?}");
        println!("    块结束，注意各自的销毁顺序");
    }

    step(10, "edition 2024：块尾表达式里的临时值先于局部变量 drop");
    let n = tail_temp_demo();
    println!("    tail_demo 返回 {n}");
    println!(
        "    （edition 2021 里顺序相反：局部变量先 drop，临时值后 drop，会导致借用检查的怪问题）"
    );

    step(11, "panic 展开时的 drop（catch_unwind 捕获，程序继续）");
    // 屏蔽默认的 panic 消息，输出更干净
    let default_hook = panic::take_hook();
    panic::set_hook(Box::new(|_| {
        println!("    [panic hook] 发生 panic，开始展开（unwinding）");
    }));
    let log = RefCell::new(Vec::<&str>::new());
    let result = panic::catch_unwind(AssertUnwindSafe(|| {
        let _g1 = Noisy::new("unwind-1");
        let _g2 = Noisy::new("unwind-2");
        log.borrow_mut().push("进入 panic 之前");
        if log.borrow().len() == 1 {
            panic!("故意 panic");
        }
        println!("    （不会执行到这里）");
    }));
    panic::set_hook(default_hook);
    println!("    catch_unwind 返回 Err：{}", result.is_err());
    println!("    log = {:?}", log.borrow());
    println!(
        "    上面 unwind-2、unwind-1 在展开时按逆序被 drop，这就是 RAII 能在 panic 时仍保证清理的原因"
    );

    step(12, "main 结束：最后声明的局部变量最先 drop");
    let _first = Noisy::new("main 里的 first");
    let _second = Noisy::new("main 里的 second");
    println!("    main 即将返回");
}
