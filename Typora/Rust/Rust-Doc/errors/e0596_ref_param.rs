// expect: E0596
// 编译错误博物馆 · E0596 · 通过 & 引用参数修改数据
//
// 【心智模型】
// 函数签名就是契约：`&T` 承诺"我只读"，`&mut T` 才允许修改。调用者靠签名判断自己的数据会不会被改。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0596_ref_param.rs
//   diff -u errors/e0596_ref_param.rs errors/fixed/e0596_ref_param.rs      # 对照修复版
//   bash tools/check_errors.sh e0596_ref_param                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0596） =====
pub fn add(v: &Vec<i32>) {
    v.push(1);
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0596_ref_param.rs 内容相同）。
pub mod fixed {
    pub fn add(v: &mut Vec<i32>) {
        v.push(1);
    }
}
