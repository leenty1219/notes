// expect: E0005
// 编译错误博物馆 · E0005 · let 里用了可能匹配失败的模式
//
// 【心智模型】
// `let` 语句没有地方放"失败了怎么办"。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0005_refutable_pattern_in_let.rs
//   diff -u errors/e0005_refutable_pattern_in_let.rs errors/fixed/e0005_refutable_pattern_in_let.rs      # 对照修复版
//   bash tools/check_errors.sh e0005_refutable_pattern_in_let                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0005） =====
pub fn get(opt: Option<i32>) -> i32 {
    let Some(x) = opt;
    x
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0005_refutable_pattern_in_let.rs 内容相同）。
pub mod fixed {
    pub fn get(opt: Option<i32>) -> i32 {
        let Some(x) = opt else {
            return 0;
        };
        x
    }
}
