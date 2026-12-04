// expect: E0277
// 编译错误博物馆 · E0277 · 在返回 () 的函数里使用 ?
//
// 【心智模型】
// `?` 展开后等价于 `match r { Ok(v) => v, Err(e) => return Err(From::from(e)) }`。函数没有返回 Result，这个 return 就无处安放。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0277_question_in_unit_fn.rs
//   diff -u errors/e0277_question_in_unit_fn.rs errors/fixed/e0277_question_in_unit_fn.rs      # 对照修复版
//   bash tools/check_errors.sh e0277_question_in_unit_fn                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0277） =====
pub fn demo() {
    let n: i32 = "5".parse()?;
    println!("{n}");
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0277_question_in_unit_fn.rs 内容相同）。
pub mod fixed {
    pub fn demo() -> Result<(), std::num::ParseIntError> {
        let n: i32 = "5".parse()?;
        println!("{n}");
        Ok(())
    }
}
