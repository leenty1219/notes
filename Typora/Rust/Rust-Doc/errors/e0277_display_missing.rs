// expect: E0277
// 编译错误博物馆 · E0277 · 结构体没有实现 Display 就用 {} 打印
//
// 【心智模型】
// Display 是"给人看的格式"，每种类型的合适格式不同，编译器猜不出来，所以必须你自己实现。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0277_display_missing.rs
//   diff -u errors/e0277_display_missing.rs errors/fixed/e0277_display_missing.rs      # 对照修复版
//   bash tools/check_errors.sh e0277_display_missing                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0277） =====
pub struct P;

pub fn demo() {
    println!("{}", P);
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0277_display_missing.rs 内容相同）。
pub mod fixed {
    use std::fmt;

    pub struct P;

    impl fmt::Display for P {
        fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
            write!(f, "P")
        }
    }

    pub fn demo() {
        println!("{}", P);
    }
}
