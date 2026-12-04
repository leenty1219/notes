// expect: E0038
// 编译错误博物馆 · E0038 · trait 不能做成 trait object（dyn 不兼容）
//
// 【心智模型】
// 通过 `dyn Cl` 调用时，编译器不知道具体类型，所以不知道 `Self` 的大小，也无法为泛型方法生成每个实例化的虚表项。旧术语叫 object safety（对象安全）。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0038_not_dyn_compatible.rs
//   diff -u errors/e0038_not_dyn_compatible.rs errors/fixed/e0038_not_dyn_compatible.rs      # 对照修复版
//   bash tools/check_errors.sh e0038_not_dyn_compatible                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0038） =====
pub trait Cl {
    fn dup(&self) -> Self;
}

pub fn f(_x: &dyn Cl) {}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0038_not_dyn_compatible.rs 内容相同）。
pub mod fixed {
    pub trait Cl {
        fn dup(&self) -> Self
        where
            Self: Sized;
    }

    pub fn f(_x: &dyn Cl) {}
}
