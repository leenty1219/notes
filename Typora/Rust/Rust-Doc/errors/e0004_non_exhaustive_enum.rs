// expect: E0004
// 编译错误博物馆 · E0004 · match 没有覆盖所有变体
//
// 【心智模型】
// 穷尽性检查让"加一个新变体"变成编译器逐处提醒你修改的清单，而不是运行时 bug。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0004_non_exhaustive_enum.rs
//   diff -u errors/e0004_non_exhaustive_enum.rs errors/fixed/e0004_non_exhaustive_enum.rs      # 对照修复版
//   bash tools/check_errors.sh e0004_non_exhaustive_enum                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0004） =====
pub enum Dir {
    North,
    South,
    East,
    West,
}

pub fn name(d: Dir) -> &'static str {
    match d {
        Dir::North => "n",
        Dir::South => "s",
        Dir::East => "e",
    }
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0004_non_exhaustive_enum.rs 内容相同）。
pub mod fixed {
    pub enum Dir {
        North,
        South,
        East,
        West,
    }

    pub fn name(d: Dir) -> &'static str {
        match d {
            Dir::North => "n",
            Dir::South => "s",
            Dir::East => "e",
            Dir::West => "w",
        }
    }
}
