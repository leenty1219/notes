// 修复版：对应 errors/e0438_const_not_member_of_trait.rs（E0438）。
// 检查：bash tools/check_errors.sh e0438_const_not_member_of_trait

pub trait A {
    const X: i32;
}

pub struct S;

impl A for S {
    const X: i32 = 1;
}
