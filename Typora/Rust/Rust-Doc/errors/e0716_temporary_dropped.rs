// expect: E0716
// 编译错误博物馆 · E0716 · 临时值在语句结束时就被丢弃了
//
// 【心智模型】
// `String::from("hi")` 产生的临时值在本条语句末尾被销毁，`.as_str()` 借来的指针随之失效。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0716_temporary_dropped.rs
//   diff -u errors/e0716_temporary_dropped.rs errors/fixed/e0716_temporary_dropped.rs      # 对照修复版
//   bash tools/check_errors.sh e0716_temporary_dropped                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0716） =====
pub fn demo() {
    let s: &str = String::from("hello").as_str();
    println!("{s}");
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0716_temporary_dropped.rs 内容相同）。
pub mod fixed {
    pub fn demo() {
        let owned = String::from("hello");
        let s: &str = owned.as_str();
        println!("{s}");
    }
}
