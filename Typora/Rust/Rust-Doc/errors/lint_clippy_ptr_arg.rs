// expect: clippy:ptr_arg
// 编译错误博物馆 · clippy ptr_arg · 参数用了 &Vec<T> / &String
//
// 【心智模型】
// `&[T]` 更通用：Vec、数组、切片都能传入（`&Vec<T>` 会自动转换成 `&[T]`），而且少了一层间接。
//
// 【怎么玩】
//   clippy-driver --edition 2024 --crate-type lib --out-dir /tmp errors/lint_clippy_ptr_arg.rs
//   diff -u errors/lint_clippy_ptr_arg.rs errors/fixed/lint_clippy_ptr_arg.rs      # 对照修复版
//   bash tools/check_errors.sh lint_clippy_ptr_arg                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码能编译通过，但会收到 clippy 警告 ptr_arg =====
pub fn count(v: &Vec<i32>) -> usize {
    v.len()
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/lint_clippy_ptr_arg.rs 内容相同）。
pub mod fixed {
    pub fn count(v: &[i32]) -> usize {
        v.len()
    }
}
