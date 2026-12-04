//! restaurant::back_of_house::kitchen —— 厨房。演示 crate:: / self:: / super:: / super::super:: 四种路径起点。

// 绝对路径引入：从 crate 根开始
use crate::restaurant::front_of_house::serving;

pub fn cook_for_table() {
    println!("  [{}] 厨房开工", module_path!());

    // self:: —— 当前模块（kitchen）里的项
    self::prep_ingredients();

    // super:: —— 父模块（back_of_house）。fix_incorrect_order 是私有的，
    // 但「子模块可以访问祖先模块的私有项」，所以通过 super::cook_dish 间接用到它。
    super::cook_dish("宫保鸡丁");

    // super::super:: —— 祖父模块（restaurant）再往下走到 front_of_house
    super::super::front_of_house::serving::serve_order("宫保鸡丁");

    // crate:: —— 从根出发的绝对路径（已经通过 use 引入了 serving）
    let total = serving::take_payment();
    println!("  [{}] 结账完成，金额 {total}", module_path!());
}

fn prep_ingredients() {
    println!("  [{}] 备料（私有函数，self:: 调用）", module_path!());
}
