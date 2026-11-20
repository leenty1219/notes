// expect: E0382
// 编译错误博物馆 · E0382 · 值被移动后再使用
//
// 【心智模型】
// String、Vec 这类拥有堆内存的值只有一个主人。`let t = s;` 把所有权交给了 t，
// s 就成了"空壳"，编译器禁止再读它，这样每块内存只会被释放一次。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0382_use_after_move.rs
//   diff -u errors/e0382_use_after_move.rs errors/fixed/e0382_use_after_move.rs      # 对照修复版
//   bash tools/check_errors.sh e0382_use_after_move                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0382） =====
pub fn demo() {
    let s = String::from("hello");
    let t = s;
    println!("{s} {t}");
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0382_use_after_move.rs 内容相同）。
pub mod fixed {
    pub fn demo() {
        let s = String::from("hello");
        let t = s.clone();
        println!("{s} {t}");
    }
}
