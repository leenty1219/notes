//! 练习：整数溢出（Integer Overflow）
//!
//! 先读：`docs/ch03-common-concepts.md` 的 3.2 节「整数溢出」。

/// 计算 n 的阶乘（n! = 1 * 2 * ... * n）。结果超出 u64 时返回 `None`。
/// 提示：`checked_mul` 溢出时返回 `None`；0! = 1。
pub fn checked_factorial(n: u32) -> Option<u64> {
    (1..=u64::from(n)).try_fold(1u64, |acc, k| acc.checked_mul(k))
}

/// 把所有字节加起来，结果按 u8 回绕（wrapping），不 panic。
/// 例：[200, 100] 的和是 300，回绕后是 44。
pub fn wrapping_checksum(bytes: &[u8]) -> u8 {
    bytes.iter().fold(0u8, |acc, &b| acc.wrapping_add(b))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn factorial_small_values() {
        assert_eq!(checked_factorial(0), Some(1));
        assert_eq!(checked_factorial(5), Some(120));
    }

    #[test]
    fn factorial_last_value_that_fits() {
        assert_eq!(checked_factorial(20), Some(2_432_902_008_176_640_000));
    }

    #[test]
    fn factorial_overflow_is_none() {
        assert_eq!(checked_factorial(21), None);
    }

    #[test]
    fn checksum_wraps_around() {
        assert_eq!(wrapping_checksum(&[]), 0);
        assert_eq!(wrapping_checksum(&[1, 2, 3]), 6);
        assert_eq!(wrapping_checksum(&[200, 100]), 44);
    }
}
