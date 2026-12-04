// expect: E0499
// 编译错误博物馆 · E0499 · 同时可变借用 Vec 的两个元素
//
// 【心智模型】
// 下标运算 `v[i]` 本质是调用 `IndexMut::index_mut(&mut v, i)`，借用的是整个 v，借用检查器看不到索引的值。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0499_two_slice_elements.rs
//   diff -u errors/e0499_two_slice_elements.rs errors/fixed/e0499_two_slice_elements.rs      # 对照修复版
//   bash tools/check_errors.sh e0499_two_slice_elements                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0499） =====
pub fn demo(v: &mut Vec<i32>) {
    let a = &mut v[0];
    let b = &mut v[1];
    std::mem::swap(a, b);
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0499_two_slice_elements.rs 内容相同）。
pub mod fixed {
    pub fn demo(v: &mut [i32]) {
        let (left, right) = v.split_at_mut(1);
        std::mem::swap(&mut left[0], &mut right[0]);
    }
}
