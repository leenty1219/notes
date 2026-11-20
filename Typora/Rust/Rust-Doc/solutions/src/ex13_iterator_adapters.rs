//! 练习：迭代器适配器与消费者（Iterator Adapters and Consumers）
//!
//! 先读：`docs/ch13-closures-iterators.md` 的 13.2 节（适配器与消费者、`collect`）。

/// 取出奇数元素，各自平方，再求和。空切片返回 0。
/// 提示：`filter`、`map`、`sum`。
pub fn sum_of_odd_squares(values: &[i32]) -> i32 {
    values
        .iter()
        .filter(|&&x| x % 2 != 0)
        .map(|&x| x * x)
        .sum()
}

/// 取出偶数元素，格式化成 "#2" 这样的字符串，收集成 `Vec<String>`。
pub fn even_labels(values: &[u32]) -> Vec<String> {
    values
        .iter()
        .filter(|&&v| v % 2 == 0)
        .map(|v| format!("#{v}"))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sums_squares_of_odds() {
        assert_eq!(sum_of_odd_squares(&[1, 2, 3, 4, 5]), 35);
        assert_eq!(sum_of_odd_squares(&[]), 0);
    }

    #[test]
    fn labels_even_numbers() {
        assert_eq!(even_labels(&[1, 2, 3, 4]), vec!["#2".to_string(), "#4".to_string()]);
    }
}
