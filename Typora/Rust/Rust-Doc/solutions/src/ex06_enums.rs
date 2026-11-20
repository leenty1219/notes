//! 练习：枚举与 match（Enums and match）
//!
//! 先读：`docs/ch06-enums-and-match.md` 的 6.1 节（变体可以携带数据）和 6.2 节（match 控制流）。

use std::f64::consts::PI;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Shape {
    /// 圆，携带半径
    Circle(f64),
    /// 矩形，携带宽和高（结构体式变体）
    Rect { width: f64, height: f64 },
    /// 正方形，携带边长
    Square(f64),
}

/// 返回图形面积。圆：pi * r * r；矩形：宽 * 高；正方形：边长 * 边长。
/// 提示：用 `match` 分别处理三种变体。
pub fn area(shape: &Shape) -> f64 {
    match *shape {
        Shape::Circle(r) => PI * r * r,
        Shape::Rect { width, height } => width * height,
        Shape::Square(side) => side * side,
    }
}

/// 只有圆返回 true。提示：`matches!` 宏可以判断变体。
pub fn is_round(shape: &Shape) -> bool {
    matches!(shape, Shape::Circle(_))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::PI;

    fn approx(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn circle_area() {
        assert!(approx(area(&Shape::Circle(1.0)), PI));
        assert!(approx(area(&Shape::Circle(2.0)), 4.0 * PI));
    }

    #[test]
    fn rect_and_square_area() {
        assert_eq!(area(&Shape::Rect { width: 2.0, height: 3.0 }), 6.0);
        assert_eq!(area(&Shape::Square(2.0)), 4.0);
    }

    #[test]
    fn only_circles_are_round() {
        assert!(is_round(&Shape::Circle(1.0)));
        assert!(!is_round(&Shape::Square(1.0)));
    }
}
