// expect: E0425
// 编译错误博物馆 · E0425 · 找不到这个类型名
//
// 【心智模型】
// 与 E0433 的区别：这里是出现在"类型位置"的名字找不到，E0433 说的是路径中间的某一段找不到。老资料里这类错误叫 E0412；本机 rustc 1.97 实测统一报 E0425。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0425_unknown_type.rs
//   diff -u errors/e0425_unknown_type.rs errors/fixed/e0425_unknown_type.rs      # 对照修复版
//   bash tools/check_errors.sh e0425_unknown_type                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0425） =====
pub fn len(x: Strng) -> usize {
    x.len()
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0425_unknown_type.rs 内容相同）。
pub mod fixed {
    pub fn len(x: String) -> usize {
        x.len()
    }
}
