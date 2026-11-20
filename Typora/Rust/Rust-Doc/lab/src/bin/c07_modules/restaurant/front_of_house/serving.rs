//! restaurant::front_of_house::serving —— 上菜与收银。演示 super:: 与兄弟模块的访问。

pub fn take_order(dish: &str) {
    println!("  [{}] 记下点单：{dish}", module_path!());
    // super:: 相对路径：往上走一层（front_of_house），再进入兄弟模块 hosting。
    // reserve_capacity 是 pub(super)：可见范围正好是 front_of_house 子树，所以这里能调用。
    super::hosting::reserve_capacity();
}

pub fn serve_order(dish: &str) {
    println!("  [{}] 上菜：{dish}", module_path!());
}

pub fn take_payment() -> u32 {
    // 也可以 `use super::hosting;` 之后写 hosting::queue_length()
    use super::hosting;
    let q = hosting::queue_length();
    println!("  [{}] 收银；队伍里还有 {q} 桌", module_path!());
    q as u32 * 100
}
