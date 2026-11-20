//! 练习：Vec 的常用操作（Vec Operations）
//!
//! 先读：`docs/ch08-collections.md` 的 8.1 节（Vec 的创建、更新、遍历）和 8.1.8 节（Vec 方法大全）。

/// 排序并去掉重复元素，返回结果。例：[3, 1, 3, 2, 1] 变成 [1, 2, 3]。
/// 提示：`sort` 和 `dedup` 都是原地修改的方法。
pub fn sorted_unique(mut v: Vec<i32>) -> Vec<i32> {
    v.sort();
    v.dedup();
    v
}

/// 返回「到当前位置为止的最大值」序列。例：[1, 3, 2, 5, 4] 变成 [1, 3, 3, 5, 5]。空切片返回空 Vec。
pub fn running_max(values: &[i32]) -> Vec<i32> {
    let mut out = Vec::with_capacity(values.len());
    let mut best = i32::MIN;
    for &v in values {
        best = best.max(v);
        out.push(best);
    }
    out
}

/// 原地删除所有负数。提示：`retain` 保留满足条件的元素。
pub fn drop_negatives(v: &mut Vec<i32>) {
    v.retain(|&x| x >= 0);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sorts_and_dedups() {
        assert_eq!(sorted_unique(vec![3, 1, 3, 2, 1]), vec![1, 2, 3]);
    }

    #[test]
    fn running_max_tracks_largest_so_far() {
        assert_eq!(running_max(&[1, 3, 2, 5, 4]), vec![1, 3, 3, 5, 5]);
        assert_eq!(running_max(&[]), Vec::<i32>::new());
    }

    #[test]
    fn removes_negatives_in_place() {
        let mut v = vec![1, -2, 3, -4];
        drop_negatives(&mut v);
        assert_eq!(v, vec![1, 3]);
    }
}
