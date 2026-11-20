// expect: E0277
// 编译错误博物馆 · E0277 · 没有 derive(Debug) 就用 {:?} 打印
//
// 【心智模型】
// derive 是最便宜的实现方式：编译器按字段逐个生成。它不会默认开启，是为了让你有意识地决定哪些类型可以被打印。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0277_debug_missing.rs
//   diff -u errors/e0277_debug_missing.rs errors/fixed/e0277_debug_missing.rs      # 对照修复版
//   bash tools/check_errors.sh e0277_debug_missing                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0277） =====
pub struct P {
    pub x: i32,
}

pub fn demo() {
    let p = P { x: 1 };
    println!("{:?}", p);
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0277_debug_missing.rs 内容相同）。
pub mod fixed {
    #[derive(Debug)]
    pub struct P {
        pub x: i32,
    }

    pub fn demo() {
        let p = P { x: 1 };
        println!("{:?}", p);
    }
}
