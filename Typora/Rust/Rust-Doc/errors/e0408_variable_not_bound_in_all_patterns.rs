// expect: E0408
// 编译错误博物馆 · E0408 · `|` 连接的模式里绑定的变量不一致
//
// 【心智模型】
// 无论走哪个分支，分支体里使用的变量都必须有值。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0408_variable_not_bound_in_all_patterns.rs
//   diff -u errors/e0408_variable_not_bound_in_all_patterns.rs errors/fixed/e0408_variable_not_bound_in_all_patterns.rs      # 对照修复版
//   bash tools/check_errors.sh e0408_variable_not_bound_in_all_patterns                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0408） =====
pub enum E {
    A(i32),
    B(i32),
}

pub fn get(e: E) -> i32 {
    match e {
        E::A(x) | E::B(y) => 0,
    }
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0408_variable_not_bound_in_all_patterns.rs 内容相同）。
pub mod fixed {
    pub enum E {
        A(i32),
        B(i32),
    }

    pub fn get(e: E) -> i32 {
        match e {
            E::A(x) | E::B(x) => x,
        }
    }
}
