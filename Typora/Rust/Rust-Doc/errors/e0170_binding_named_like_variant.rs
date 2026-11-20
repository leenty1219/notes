// expect: E0170
// 编译错误博物馆 · E0170 · 模式里的名字和枚举变体同名，却被当成了变量绑定
//
// 【心智模型】
// 模式里的裸标识符默认是"新变量"。这条 deny 级别的 lint 专门抓这个陷阱，否则第一个分支会吞掉所有值。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0170_binding_named_like_variant.rs
//   diff -u errors/e0170_binding_named_like_variant.rs errors/fixed/e0170_binding_named_like_variant.rs      # 对照修复版
//   bash tools/check_errors.sh e0170_binding_named_like_variant                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0170） =====
pub enum Dir {
    North,
    South,
}

pub fn name(d: Dir) -> &'static str {
    match d {
        North => "n",
        South => "s",
    }
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0170_binding_named_like_variant.rs 内容相同）。
pub mod fixed {
    pub enum Dir {
        North,
        South,
    }

    pub fn name(d: Dir) -> &'static str {
        match d {
            Dir::North => "n",
            Dir::South => "s",
        }
    }
}
