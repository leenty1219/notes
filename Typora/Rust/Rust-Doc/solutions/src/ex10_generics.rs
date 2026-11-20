//! 练习：泛型（Generics）
//!
//! 先读：`docs/ch10-generics.md` 的「在函数定义中使用泛型」「在结构体定义中使用泛型」「在方法定义中使用泛型」。

/// 返回切片里最大的元素。元素类型 T 需要可比较、可复制。空切片返回 `None`。
pub fn largest<T: PartialOrd + Copy>(items: &[T]) -> Option<T> {
    let (&first, rest) = items.split_first()?;
    let mut best = first;
    for &x in rest {
        if x > best {
            best = x;
        }
    }
    Some(best)
}

/// 一对同类型的值。
#[derive(Debug)]
pub struct Pair<T> {
    pub left: T,
    pub right: T,
}

impl<T: PartialOrd> Pair<T> {
    /// 构造函数（关联函数，没有 self）。
    pub fn new(left: T, right: T) -> Self {
        Pair { left, right }
    }

    /// 返回较大的那个值的引用。两个值相等时返回 `left`。
    pub fn larger(&self) -> &T {
        if self.right > self.left {
            &self.right
        } else {
            &self.left
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn largest_of_numbers() {
        assert_eq!(largest(&[3, 9, 2]), Some(9));
    }

    #[test]
    fn largest_of_chars() {
        assert_eq!(largest(&['a', 'z', 'c']), Some('z'));
    }

    #[test]
    fn largest_of_empty_is_none() {
        assert_eq!(largest::<i32>(&[]), None);
    }

    #[test]
    fn pair_larger() {
        assert_eq!(*Pair::new(1, 5).larger(), 5);
        assert_eq!(*Pair::new(7, 2).larger(), 7);
    }
}
