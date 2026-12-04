//! # d05_drop_trace：用 Drop 追踪对象生命周期与销毁顺序
//!
//! 运行：`cargo run -p lab --bin d05_drop_trace`
//! 观察：变量按"声明的逆序"销毁；结构体字段按"声明顺序"销毁；
//!       `drop(x)` 提前销毁；`mem::forget` 让 Drop 永不执行；panic 展开时局部变量照样被 drop。
//!
//! 试着改改：
//! 1. 交换 main 里 `_a`、`_b` 的声明顺序，看销毁顺序如何变。
//! 2. 对已经 `drop(c)` 的 c 再使用：编译错误 E0382（borrow of moved value）。
//! 3. 给 `Noisy` 再 `#[derive(Copy, Clone)]`：编译错误 E0184（Copy 与 Drop 不能共存）。
//! 4. 把 `let _ = Noisy::new("下划线")` 改成 `let _x = ...`，对比销毁时机（`_` 立刻销毁，`_x` 活到作用域末）。

use std::panic::{self, AssertUnwindSafe};

struct Noisy(&'static str);

impl Noisy {
    fn new(name: &'static str) -> Self {
        println!("  创建 {name}");
        Noisy(name)
    }
}

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("  销毁 {}", self.0);
    }
}

struct Pair {
    _first: Noisy,
    _second: Noisy,
}

fn main() {
    println!("1. 局部变量：声明的逆序销毁");
    {
        let _a = Noisy::new("a");
        let _b = Noisy::new("b");
    }

    println!("2. 结构体字段：按声明顺序销毁");
    {
        let _p = Pair {
            _first: Noisy::new("first"),
            _second: Noisy::new("second"),
        };
    }

    println!("3. drop(x) 提前销毁；`let _ =` 立刻销毁");
    let c = Noisy::new("c");
    drop(c);
    let _ = Noisy::new("下划线");
    println!("  （上一行的值已经销毁了）");

    println!("4. mem::forget：Drop 永不执行（内存泄漏，安全但通常是 bug）");
    std::mem::forget(Noisy::new("被遗忘的"));

    println!("5. panic 展开时也会 drop 局部变量");
    panic::set_hook(Box::new(|_| {})); // 静音默认钩子，让输出更干净
    let r = panic::catch_unwind(AssertUnwindSafe(|| {
        let _guard = Noisy::new("guard");
        panic!("boom");
    }));
    let _ = panic::take_hook();
    println!("  catch_unwind is_err = {}", r.is_err());

    println!("6. Vec 里的元素：按下标顺序销毁");
    #[allow(clippy::useless_vec)] // 故意用 Vec 演示 Vec 元素的销毁顺序
    let _v = vec![Noisy::new("v0"), Noisy::new("v1")];
    println!("main 结束，开始销毁 _v：");
}
