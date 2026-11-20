// expect: E0283
// 编译错误博物馆 · E0283 · collect 不知道要收集成什么
//
// 【心智模型】
// collect 可以造出 Vec、HashSet、String、Result<Vec<_>,_> 等许多东西，编译器不会替你选。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0283_collect_needs_type.rs
//   diff -u errors/e0283_collect_needs_type.rs errors/fixed/e0283_collect_needs_type.rs      # 对照修复版
//   bash tools/check_errors.sh e0283_collect_needs_type                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0283） =====
pub fn demo() {
    let v = (0..3).collect();
    drop(v);
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0283_collect_needs_type.rs 内容相同）。
pub mod fixed {
    pub fn demo() {
        let v: Vec<i32> = (0..3).collect();
        drop(v);
    }
}
