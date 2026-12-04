//! 练习：结构体与方法（Structs and Methods）
//!
//! 先读：`docs/ch05-structs.md` 的 5.1 节（定义与实例化结构体）和 5.3 节（方法语法）。

#[derive(Debug, Clone, PartialEq)]
pub struct Rectangle {
    pub width: u32,
    pub height: u32,
}

impl Rectangle {
    /// 面积 = 宽 * 高。
    pub fn area(&self) -> u32 {
        self.width * self.height
    }

    /// `self` 能否完全装下 `other`：宽和高都要不小于 `other` 的对应值。
    pub fn can_hold(&self, other: &Rectangle) -> bool {
        self.width >= other.width && self.height >= other.height
    }

    /// 关联函数（没有 `self`）：返回边长为 `size` 的正方形。
    pub fn square(size: u32) -> Rectangle {
        Rectangle {
            width: size,
            height: size,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(width: u32, height: u32) -> Rectangle {
        Rectangle { width, height }
    }

    #[test]
    fn area_is_width_times_height() {
        assert_eq!(rect(5, 6).area(), 30);
    }

    #[test]
    fn can_hold_smaller_rectangle() {
        assert!(rect(8, 7).can_hold(&rect(5, 1)));
        assert!(!rect(8, 7).can_hold(&rect(9, 1)));
    }

    #[test]
    fn square_has_equal_sides() {
        assert_eq!(Rectangle::square(4), rect(4, 4));
    }
}
