// expect: E0382
// 编译错误博物馆 · E0382 · 在循环里把值移走
//
// 【心智模型】
// 编译器只看"一次循环体内能不能再次执行到这个移动"。传值 = 移走，第二轮迭代时 name 已经没了。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0382_moved_in_loop.rs
//   diff -u errors/e0382_moved_in_loop.rs errors/fixed/e0382_moved_in_loop.rs      # 对照修复版
//   bash tools/check_errors.sh e0382_moved_in_loop                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0382） =====
fn consume(s: String) -> usize {
    s.len()
}

pub fn demo() -> usize {
    let name = String::from("rust");
    let mut total = 0;
    for _ in 0..3 {
        total += consume(name);
    }
    total
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0382_moved_in_loop.rs 内容相同）。
pub mod fixed {
    fn consume(s: &str) -> usize {
        s.len()
    }

    pub fn demo() -> usize {
        let name = String::from("rust");
        let mut total = 0;
        for _ in 0..3 {
            total += consume(&name);
        }
        total
    }
}
