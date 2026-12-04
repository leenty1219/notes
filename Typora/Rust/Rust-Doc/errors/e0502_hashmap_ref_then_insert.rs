// expect: E0502
// 编译错误博物馆 · E0502 · 持有 HashMap 里的引用时又插入
//
// 【心智模型】
// HashMap 插入可能触发扩容、搬迁所有元素，旧引用会指向被释放的内存。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0502_hashmap_ref_then_insert.rs
//   diff -u errors/e0502_hashmap_ref_then_insert.rs errors/fixed/e0502_hashmap_ref_then_insert.rs      # 对照修复版
//   bash tools/check_errors.sh e0502_hashmap_ref_then_insert                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0502） =====
use std::collections::HashMap;

pub fn demo() {
    let mut m: HashMap<String, i32> = HashMap::new();
    m.insert("a".into(), 1);
    let a = m.get("a").unwrap();
    m.insert("b".into(), 2);
    println!("{a}");
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0502_hashmap_ref_then_insert.rs 内容相同）。
pub mod fixed {
    use std::collections::HashMap;

    pub fn demo() {
        let mut m: HashMap<String, i32> = HashMap::new();
        m.insert("a".into(), 1);
        let a = *m.get("a").unwrap();
        m.insert("b".into(), 2);
        println!("{a}");
    }
}
