// expect: E0597
// 编译错误博物馆 · E0597 · 被借用的值在内层作用域里就销毁了
//
// 【心智模型】
// x 在内层花括号结束时被销毁，r 却在外层继续使用，这就是教科书式的悬空引用。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0597_inner_scope.rs
//   diff -u errors/e0597_inner_scope.rs errors/fixed/e0597_inner_scope.rs      # 对照修复版
//   bash tools/check_errors.sh e0597_inner_scope                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0597） =====
pub fn demo() {
    let r;
    {
        let x = 5;
        r = &x;
    }
    println!("{r}");
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0597_inner_scope.rs 内容相同）。
pub mod fixed {
    pub fn demo() {
        let x = 5;
        let r = &x;
        println!("{r}");
    }
}
