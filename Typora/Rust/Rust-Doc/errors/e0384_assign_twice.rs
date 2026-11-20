// expect: E0384
// 编译错误博物馆 · E0384 · 给不可变变量重复赋值
//
// 【心智模型】
// `let` 绑定默认是只读的。想改就必须在声明处明确写出 `mut`，让读代码的人一眼知道哪些变量会变。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0384_assign_twice.rs
//   diff -u errors/e0384_assign_twice.rs errors/fixed/e0384_assign_twice.rs      # 对照修复版
//   bash tools/check_errors.sh e0384_assign_twice                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0384） =====
pub fn demo() -> i32 {
    let x = 1;
    x = 2;
    x
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0384_assign_twice.rs 内容相同）。
pub mod fixed {
    pub fn demo() -> i32 {
        let mut x = 1;
        x += 1;
        x
    }
}
