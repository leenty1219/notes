// expect: E0782
// 编译错误博物馆 · E0782 · trait 当类型用时必须写 dyn
//
// 【心智模型】
// 加 `dyn` 是为了让读代码的人一眼看出"这里发生动态分发"。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0782_missing_dyn.rs
//   diff -u errors/e0782_missing_dyn.rs errors/fixed/e0782_missing_dyn.rs      # 对照修复版
//   bash tools/check_errors.sh e0782_missing_dyn                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0782） =====
pub trait Animal {
    fn name(&self) -> String;
}

pub fn f(_a: Box<Animal>) {}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0782_missing_dyn.rs 内容相同）。
pub mod fixed {
    pub trait Animal {
        fn name(&self) -> String;
    }

    pub fn f(_a: Box<dyn Animal>) {}
}
