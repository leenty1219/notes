// expect: E0382
// 编译错误博物馆 · E0382 · match 把内部的值移走了
//
// 【心智模型】
// 模式 `Some(s)` 把 String 从 opt 里搬到了 s，opt 只剩一个被掏空的壳。"borrow of partially moved value" 就是这个意思。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0382_match_moves_binding.rs
//   diff -u errors/e0382_match_moves_binding.rs errors/fixed/e0382_match_moves_binding.rs      # 对照修复版
//   bash tools/check_errors.sh e0382_match_moves_binding                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0382） =====
pub fn demo() {
    let opt = Some(String::from("hi"));
    match opt {
        Some(s) => println!("{s}"),
        None => {}
    }
    println!("{opt:?}");
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0382_match_moves_binding.rs 内容相同）。
pub mod fixed {
    pub fn demo() {
        let opt = Some(String::from("hi"));
        match &opt {
            Some(s) => println!("{s}"),
            None => {}
        }
        println!("{opt:?}");
    }
}
