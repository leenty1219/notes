// expect: E0499
// 编译错误博物馆 · E0499 · 同时存在两个可变借用
//
// 【心智模型】
// 可变借用 = 独占访问。两个 `&mut` 同时活着，就可能通过其中一个修改数据而让另一个看到"被改过的世界"（数据竞争、迭代器失效的根源）。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0499_two_mut_borrows.rs
//   diff -u errors/e0499_two_mut_borrows.rs errors/fixed/e0499_two_mut_borrows.rs      # 对照修复版
//   bash tools/check_errors.sh e0499_two_mut_borrows                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0499） =====
pub fn demo() {
    let mut s = String::from("a");
    let r1 = &mut s;
    let r2 = &mut s;
    r1.push('x');
    r2.push('y');
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0499_two_mut_borrows.rs 内容相同）。
pub mod fixed {
    pub fn demo() {
        let mut s = String::from("a");
        let r1 = &mut s;
        r1.push('x');
        let r2 = &mut s;
        r2.push('y');
    }
}
