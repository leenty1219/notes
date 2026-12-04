// expect: E0505
// 编译错误博物馆 · E0505 · 借用还活着时移走了值
//
// 【心智模型】
// 引用 r 指向 s 的内存。s 一旦移走，r 就悬空了；所以只要 r 之后还会被使用，s 就不能被移动。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0505_move_out_while_borrowed.rs
//   diff -u errors/e0505_move_out_while_borrowed.rs errors/fixed/e0505_move_out_while_borrowed.rs      # 对照修复版
//   bash tools/check_errors.sh e0505_move_out_while_borrowed                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0505） =====
pub fn demo() {
    let s = String::from("hi");
    let r = &s;
    let t = s;
    println!("{r} {t}");
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0505_move_out_while_borrowed.rs 内容相同）。
pub mod fixed {
    pub fn demo() {
        let s = String::from("hi");
        let r = &s;
        println!("{r}");
        let t = s;
        println!("{t}");
    }
}
