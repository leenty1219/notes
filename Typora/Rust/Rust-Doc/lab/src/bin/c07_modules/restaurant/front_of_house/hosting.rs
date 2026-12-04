//! restaurant::front_of_house::hosting —— 迎宾。演示各档可见性。

/// pub：任何能「走到」这个模块的地方都能调用。
pub fn add_to_waitlist() {
    println!("  [{}] 加入等位队列", module_path!());
    reserve_capacity(); // 同一模块内：私有 / pub(super) 项当然可用
}

pub fn seat_at_table() {
    println!("  [{}] 带客人入座", module_path!());
}

/// pub(super)：只对「父模块」（front_of_house）及其所有子孙可见，
/// 所以兄弟模块 serving 可以调用，但 restaurant 根或 main 不行。
pub(super) fn reserve_capacity() {
    println!("  [{}] 预留座位（pub(super)）", module_path!());
}

/// pub(in 路径)：指定可见范围为某个祖先模块。这里是整个 restaurant 子树。
pub(in crate::restaurant) fn audit_log(msg: &str) {
    println!(
        "  [{}] 审计日志：{msg}（pub(in crate::restaurant)）",
        module_path!()
    );
}

/// pub(crate)：整个 crate 内可见，外部 crate 不可见。库开发里「内部公共」的最常用档位。
pub(crate) fn queue_length() -> usize {
    3
}

/// 私有（默认）：只有本模块及其子模块（比如下面的 tests）能用。
fn secret_table_number() -> u32 {
    7
}

/// 同一模块里可以公开地暴露「私有函数的结果」（但不暴露函数本身）。
pub fn lucky_table() -> u32 {
    secret_table_number() + 1
}

// ───── 测试模块预览：`#[cfg(test)]` 只在 `cargo test` 时编译 ─────
#[cfg(test)]
mod tests {
    // 子模块默认看不到父模块的名字，要 use super::* 引入（子模块可以访问父模块的私有项）。
    use super::*;

    #[test]
    fn can_call_private_function_from_child_module() {
        assert_eq!(secret_table_number(), 7); // 私有函数：子模块 tests 可以直接调用
        assert_eq!(lucky_table(), 8);
        assert_eq!(queue_length(), 3);
    }
}
