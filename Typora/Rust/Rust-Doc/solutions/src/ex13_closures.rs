//! 练习：闭包（Closures）
//!
//! 先读：`docs/ch13-closures-iterators.md` 的 13.1 节（闭包写法、三种捕获方式、`move`、`Fn` / `FnMut` / `FnOnce`、返回闭包）。

/// 返回一个闭包：接收 x，返回 x + n。用 `move` 把 n 放进闭包。
/// 返回类型写成 `impl Fn(i32) -> i32`。
pub fn make_adder(n: i32) -> impl Fn(i32) -> i32 {
    move |x| x + n
}

/// 把 `f` 连续作用两次，返回 f(f(x))。
pub fn apply_twice<F: Fn(i32) -> i32>(f: F, x: i32) -> i32 {
    f(f(x))
}

/// 返回一个计数器闭包。每次调用返回下一个数：第一次 1，第二次 2，依此类推。
/// 闭包要修改自己捕获的状态，所以它是 `FnMut`。
pub fn make_counter() -> impl FnMut() -> u32 {
    let mut count: u32 = 0;
    move || {
        count += 1;
        count
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adder_captures_n() {
        let add5 = make_adder(5);
        assert_eq!(add5(1), 6);
        assert_eq!(add5(-5), 0);
    }

    #[test]
    fn apply_twice_calls_twice() {
        assert_eq!(apply_twice(|x| x * 3, 2), 18);
        assert_eq!(apply_twice(make_adder(10), 0), 20);
    }

    #[test]
    fn counter_keeps_state() {
        let mut next = make_counter();
        assert_eq!(next(), 1);
        assert_eq!(next(), 2);
        assert_eq!(next(), 3);
    }
}
