// expect: E0133
// 编译错误博物馆 · E0133 · 解引用裸指针
//
// 【心智模型】
// 裸指针不受借用检查约束，可能为空、悬空、未对齐。编译器让你自己担保。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0133_deref_raw_pointer.rs
//   diff -u errors/e0133_deref_raw_pointer.rs errors/fixed/e0133_deref_raw_pointer.rs      # 对照修复版
//   bash tools/check_errors.sh e0133_deref_raw_pointer                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0133） =====
pub fn read(p: *const i32) -> i32 {
    *p
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0133_deref_raw_pointer.rs 内容相同）。
pub mod fixed {
    /// # Safety
    /// `p` 必须非空、对齐且指向有效的 i32。
    pub unsafe fn read(p: *const i32) -> i32 {
        // SAFETY: 由调用者保证，见上方 Safety 文档。
        unsafe { *p }
    }
}
