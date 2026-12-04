// expect: E0382
// 编译错误博物馆 · E0382 · for 循环吃掉了集合
//
// 【心智模型】
// `for x in v` 其实是 `for x in IntoIterator::into_iter(v)`，into_iter 取走了 v 的所有权，循环结束后 v 就没了。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0382_for_consumes_vec.rs
//   diff -u errors/e0382_for_consumes_vec.rs errors/fixed/e0382_for_consumes_vec.rs      # 对照修复版
//   bash tools/check_errors.sh e0382_for_consumes_vec                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0382） =====
pub fn demo() -> usize {
    let v = vec![1, 2, 3];
    for x in v {
        println!("{x}");
    }
    v.len()
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0382_for_consumes_vec.rs 内容相同）。
pub mod fixed {
    pub fn demo() -> usize {
        let v = vec![1, 2, 3];
        for x in &v {
            println!("{x}");
        }
        v.len()
    }
}
