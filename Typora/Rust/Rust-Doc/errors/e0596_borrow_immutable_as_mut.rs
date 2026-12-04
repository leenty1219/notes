// expect: E0596
// 编译错误博物馆 · E0596 · 对不可变变量调用了需要 &mut 的方法
//
// 【心智模型】
// `push` 的签名是 `&mut self`，需要对 v 做可变借用，而 `let v` 默认不可变。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0596_borrow_immutable_as_mut.rs
//   diff -u errors/e0596_borrow_immutable_as_mut.rs errors/fixed/e0596_borrow_immutable_as_mut.rs      # 对照修复版
//   bash tools/check_errors.sh e0596_borrow_immutable_as_mut                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0596） =====
pub fn demo() {
    let v = Vec::new();
    v.push(1);
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0596_borrow_immutable_as_mut.rs 内容相同）。
pub mod fixed {
    pub fn demo() -> Vec<i32> {
        let mut v = Vec::new();
        v.push(1);
        v
    }
}
