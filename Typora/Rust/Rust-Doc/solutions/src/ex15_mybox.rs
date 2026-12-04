//! 练习：自己实现 Deref（Implementing Deref）
//!
//! 先读：`docs/ch15-smart-pointers.md` 的 15.2 节（`Deref`、「实现 `Deref` trait」、「函数和方法中的隐式 deref 强制转换」）。

use std::ops::Deref;

/// 只包住一个值的类型，和 `Box<T>` 的用法相似。它把值直接放在自己内部，不做堆分配。
pub struct MyBox<T>(T);

impl<T> MyBox<T> {
    /// 把值包进 MyBox。
    pub fn new(x: T) -> MyBox<T> {
        MyBox(x)
    }
}

impl<T> Deref for MyBox<T> {
    type Target = T;

    /// 返回内部值的引用，让 `*my_box` 可以读出值。
    fn deref(&self) -> &T {
        &self.0
    }
}

/// 接收 `&str`。下面的测试把 `&MyBox<String>` 传进来，靠的是 deref 强制转换。
pub fn greet(name: &str) -> String {
    format!("Hello, {name}!")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deref_reads_inner_value() {
        let b = MyBox::new(5);
        assert_eq!(*b, 5);
    }

    #[test]
    fn deref_coercion_to_str() {
        assert_eq!(greet(&MyBox::new(String::from("Rust"))), "Hello, Rust!");
    }
}
