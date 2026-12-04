// expect: E0502
// 编译错误博物馆 · E0502 · 持有引用时修改了集合
//
// 【心智模型】
// `push` 可能触发重新分配，旧内存被释放，`first` 就成了悬空指针。借用规则把这种 bug 变成编译错误。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0502_push_while_borrowed.rs
//   diff -u errors/e0502_push_while_borrowed.rs errors/fixed/e0502_push_while_borrowed.rs      # 对照修复版
//   bash tools/check_errors.sh e0502_push_while_borrowed                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0502） =====
pub fn demo() {
    let mut v = vec![1, 2, 3];
    let first = &v[0];
    v.push(4);
    println!("{first}");
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0502_push_while_borrowed.rs 内容相同）。
pub mod fixed {
    pub fn demo() {
        let mut v = vec![1, 2, 3];
        let first = v[0];
        v.push(4);
        println!("{first}");
    }
}
