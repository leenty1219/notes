// 修复版：对应 errors/e0782_missing_dyn.rs（E0782）。
// 检查：bash tools/check_errors.sh e0782_missing_dyn

pub trait Animal {
    fn name(&self) -> String;
}

pub fn f(_a: Box<dyn Animal>) {}
