// expect: E0583
// 编译错误博物馆 · E0583 · mod 声明找不到对应文件
//
// 【心智模型】
// 分号版本的 `mod` 是"把另一个文件挂进来"。文件不存在，模块就不存在。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0583_module_file_not_found.rs
//   diff -u errors/e0583_module_file_not_found.rs errors/fixed/e0583_module_file_not_found.rs      # 对照修复版
//   bash tools/check_errors.sh e0583_module_file_not_found                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0583） =====
mod missing_module_file;

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0583_module_file_not_found.rs 内容相同）。
pub mod fixed {
    pub mod missing_module_file {
        pub fn hello() {}
    }
}
