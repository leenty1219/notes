// expect: msg:mutable reference to mutable static
// 编译错误博物馆 · 无错误码 · 2024 版对 static mut 创建引用是硬错误
//
// 【心智模型】
// 同一时刻对 static mut 创建多个引用几乎一定是未定义行为（UB）。2024 版把 `static_mut_refs` 从 warn 升为 deny。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/msg_static_mut_refs.rs
//   diff -u errors/msg_static_mut_refs.rs errors/fixed/msg_static_mut_refs.rs      # 对照修复版
//   bash tools/check_errors.sh msg_static_mut_refs                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（无错误码，错误信息含 “mutable reference to mutable static”） =====
static mut V: Vec<i32> = Vec::new();

pub fn add() {
    unsafe {
        V.push(1);
    }
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/msg_static_mut_refs.rs 内容相同）。
pub mod fixed {
    use std::sync::Mutex;

    static V: Mutex<Vec<i32>> = Mutex::new(Vec::new());

    pub fn add() {
        V.lock().unwrap().push(1);
    }
}
