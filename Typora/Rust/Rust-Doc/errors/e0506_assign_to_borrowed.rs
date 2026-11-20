// expect: E0506
// 编译错误博物馆 · E0506 · 给正被借用的变量赋值
//
// 【心智模型】
// r 读到的应该是借用那一刻的数据；中途改写会让引用看到意料之外的值，所以写入也算冲突。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0506_assign_to_borrowed.rs
//   diff -u errors/e0506_assign_to_borrowed.rs errors/fixed/e0506_assign_to_borrowed.rs      # 对照修复版
//   bash tools/check_errors.sh e0506_assign_to_borrowed                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0506） =====
pub fn demo() {
    let mut x = 5;
    let r = &x;
    x = 6;
    println!("{r}");
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0506_assign_to_borrowed.rs 内容相同）。
pub mod fixed {
    pub fn demo() {
        let mut x = 5;
        let r = &x;
        println!("{r}");
        x = 6;
        println!("{x}");
    }
}
