//! 练习：Box 与递归类型（Box and Recursive Types）
//!
//! 先读：`docs/ch15-smart-pointers.md` 的 15.1 节（用 `Box<T>` 指向堆上的数据，以及用 Box 实现递归类型）。

/// 单向链表（cons list）：`Cons(值, 下一个节点)`，`Nil` 表示空。
/// 递归的部分必须用 `Box` 包住，否则编译器无法确定类型大小。
#[derive(Debug, PartialEq)]
pub enum List {
    Cons(i32, Box<List>),
    Nil,
}

/// 把链表里所有值加起来。空链表的和为 0。
pub fn sum(list: &List) -> i32 {
    match list {
        List::Cons(v, rest) => *v + sum(rest),
        List::Nil => 0,
    }
}

/// 用切片建立链表，并保持顺序：[1, 2, 3] 变成 Cons(1, Cons(2, Cons(3, Nil)))。
/// 提示：从后往前用 `fold` 一层层包上 Box。
pub fn from_slice(values: &[i32]) -> List {
    values
        .iter()
        .rev()
        .fold(List::Nil, |tail, &v| List::Cons(v, Box::new(tail)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_list_in_order() {
        let expected = List::Cons(
            1,
            Box::new(List::Cons(2, Box::new(List::Cons(3, Box::new(List::Nil))))),
        );
        assert_eq!(from_slice(&[1, 2, 3]), expected);
        assert_eq!(from_slice(&[]), List::Nil);
    }

    #[test]
    fn sums_values() {
        assert_eq!(sum(&from_slice(&[1, 2, 3, 4])), 10);
        assert_eq!(sum(&List::Nil), 0);
    }
}
