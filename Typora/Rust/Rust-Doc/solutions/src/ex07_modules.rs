//! 练习：模块与 pub use 重导出（Modules and Re-exports）
//!
//! 先读：`docs/ch07-modules-and-packages.md` 的 7.2 节（模块与私有性）和 7.4 节（`pub use` 重导出）。

pub mod shapes {
    pub mod circle {
        /// 圆的面积：pi * r * r。
        pub fn area(radius: f64) -> f64 {
            std::f64::consts::PI * radius * radius
        }
    }

    /// 把 `circle::area` 重导出为 `shapes::circle_area`。这一行已经写好。
    pub use self::circle::area as circle_area;
}

/// 通过路径 `shapes::circle::area` 调用，结果乘以 2。
pub fn doubled_circle_area(radius: f64) -> f64 {
    2.0 * shapes::circle::area(radius)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::PI;

    fn approx(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn nested_module_function() {
        assert!(approx(shapes::circle::area(1.0), PI));
    }

    #[test]
    fn reexport_has_same_behaviour() {
        assert!(approx(shapes::circle_area(2.0), 4.0 * PI));
    }

    #[test]
    fn path_call_is_doubled() {
        assert!(approx(doubled_circle_area(1.0), 2.0 * PI));
    }
}
