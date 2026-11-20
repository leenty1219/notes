// 修复版：对应 errors/e0004_non_exhaustive_enum.rs（E0004）。
// 检查：bash tools/check_errors.sh e0004_non_exhaustive_enum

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
