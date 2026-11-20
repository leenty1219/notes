// expect: E0746
// 编译错误博物馆 · E0746 · 函数不能直接返回 dyn Trait
//
// 【心智模型】
// 返回值放在调用者的栈帧里，需要固定大小。`dyn Animal` 可能是任何实现者，大小不定。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0746_return_dyn_trait.rs
//   diff -u errors/e0746_return_dyn_trait.rs errors/fixed/e0746_return_dyn_trait.rs      # 对照修复版
//   bash tools/check_errors.sh e0746_return_dyn_trait                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0746） =====
pub trait Animal {
    fn name(&self) -> String;
}

pub struct Dog;

impl Animal for Dog {
    fn name(&self) -> String {
        "dog".to_string()
    }
}

pub fn make() -> dyn Animal {
    Dog
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0746_return_dyn_trait.rs 内容相同）。
pub mod fixed {
    pub trait Animal {
        fn name(&self) -> String;
    }

    pub struct Dog;

    impl Animal for Dog {
        fn name(&self) -> String {
            "dog".to_string()
        }
    }

    pub fn make() -> Box<dyn Animal> {
        Box::new(Dog)
    }
}
