// 修复版：对应 errors/e0310_param_may_not_live_long_enough.rs（E0310）。
// 检查：bash tools/check_errors.sh e0310_param_may_not_live_long_enough

use std::fmt::Debug;

pub fn boxed<T: Debug + 'static>(x: T) -> Box<dyn Debug> {
    Box::new(x)
}
