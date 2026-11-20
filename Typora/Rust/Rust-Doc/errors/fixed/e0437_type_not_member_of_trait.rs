// 修复版：对应 errors/e0437_type_not_member_of_trait.rs（E0437）。
// 检查：bash tools/check_errors.sh e0437_type_not_member_of_trait

pub trait A {
    type X;
}

pub struct S;

impl A for S {
    type X = i32;
}
