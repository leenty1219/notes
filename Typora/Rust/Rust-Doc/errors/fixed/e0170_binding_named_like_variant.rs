// 修复版：对应 errors/e0170_binding_named_like_variant.rs（E0170）。
// 检查：bash tools/check_errors.sh e0170_binding_named_like_variant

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
