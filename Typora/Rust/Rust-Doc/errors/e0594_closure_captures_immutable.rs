// expect: E0594
// 编译错误博物馆 · E0594 · 闭包里修改了没有 mut 的变量
//
// 【心智模型】
// 闭包会以"可变借用"的方式捕获 count，而 count 本身声明为不可变，规则与 E0384/E0596 一致。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0594_closure_captures_immutable.rs
//   diff -u errors/e0594_closure_captures_immutable.rs errors/fixed/e0594_closure_captures_immutable.rs      # 对照修复版
//   bash tools/check_errors.sh e0594_closure_captures_immutable                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0594） =====
pub fn demo() {
    let count = 0;
    let mut inc = || count += 1;
    inc();
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0594_closure_captures_immutable.rs 内容相同）。
pub mod fixed {
    pub fn demo() -> i32 {
        let mut count = 0;
        let mut inc = || count += 1;
        inc();
        count
    }
}
