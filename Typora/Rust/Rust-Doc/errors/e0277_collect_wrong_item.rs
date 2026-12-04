// expect: E0277
// 编译错误博物馆 · E0277 · collect 的目标集合与元素类型对不上
//
// 【心智模型】
// `collect` 靠 `FromIterator<Item>` 构造集合。目标集合声明接受的元素类型和迭代器吐出的类型必须匹配。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0277_collect_wrong_item.rs
//   diff -u errors/e0277_collect_wrong_item.rs errors/fixed/e0277_collect_wrong_item.rs      # 对照修复版
//   bash tools/check_errors.sh e0277_collect_wrong_item                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0277） =====
pub fn demo() -> Vec<i32> {
    let v: Vec<i32> = (0..3).map(|x| x.to_string()).collect();
    v
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0277_collect_wrong_item.rs 内容相同）。
pub mod fixed {
    pub fn demo() -> Vec<String> {
        let v: Vec<String> = (0..3).map(|x| x.to_string()).collect();
        v
    }
}
