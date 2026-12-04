// expect: E0507
// 编译错误博物馆 · E0507 · 不能从 Vec 下标里搬走元素
//
// 【心智模型】
// `v[0]` 是一个"位置表达式"：Copy 类型会被拷贝，其他类型想按值取就等于把元素从 Vec 里挖走，Vec 无法承受这种空洞。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0507_move_out_of_vec_index.rs
//   diff -u errors/e0507_move_out_of_vec_index.rs errors/fixed/e0507_move_out_of_vec_index.rs      # 对照修复版
//   bash tools/check_errors.sh e0507_move_out_of_vec_index                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0507） =====
pub fn demo() {
    let v = vec![String::from("a"), String::from("b")];
    let first = v[0];
    println!("{first}");
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0507_move_out_of_vec_index.rs 内容相同）。
pub mod fixed {
    pub fn demo() {
        let v = vec![String::from("a"), String::from("b")];
        let first = &v[0];
        println!("{first}");
    }
}
