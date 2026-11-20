// 修复版：对应 errors/e0502_hashmap_ref_then_insert.rs（E0502）。
// 检查：bash tools/check_errors.sh e0502_hashmap_ref_then_insert

use std::collections::HashMap;

pub fn demo() {
    let mut m: HashMap<String, i32> = HashMap::new();
    m.insert("a".into(), 1);
    let a = *m.get("a").unwrap();
    m.insert("b".into(), 2);
    println!("{a}");
}
