// expect: msg:expected `;`
// 编译错误博物馆 · 无错误码 · 缺少分号
//
// 【心智模型】
// 解析器在读完 `1` 后期待 `;`，却读到了 `let`，错误会指向"上一个 token 的末尾"。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/msg_expected_semicolon.rs
//   diff -u errors/msg_expected_semicolon.rs errors/fixed/msg_expected_semicolon.rs      # 对照修复版
//   bash tools/check_errors.sh msg_expected_semicolon                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（无错误码，错误信息含 “expected `;`”） =====
pub fn f() -> i32 {
    let a = 1
    let b = 2;
    a + b
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/msg_expected_semicolon.rs 内容相同）。
pub mod fixed {
    pub fn f() -> i32 {
        let a = 1;
        let b = 2;
        a + b
    }
}
