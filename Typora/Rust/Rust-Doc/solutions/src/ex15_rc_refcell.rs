//! 练习：Rc 与 RefCell（Rc and RefCell）
//!
//! 先读：`docs/ch15-smart-pointers.md` 的 15.4 节（`Rc<T>`）和 15.5 节（`RefCell<T>` 与内部可变性）。

use std::cell::RefCell;
use std::rc::Rc;

/// 创建一个 `Rc`，再 clone 出 `n` 份并让它们保持存活，返回此时的强引用计数。
/// 结果应该是 `n + 1`。提示：`Rc::clone(&x)` 和 `Rc::strong_count(&x)`。
pub fn strong_count_with_clones(n: usize) -> usize {
    let original = Rc::new(0);
    let _clones: Vec<Rc<i32>> = (0..n).map(|_| Rc::clone(&original)).collect();
    Rc::strong_count(&original)
}

/// 把每个单元格里的值加 1。cells 里的 Rc 可能指向同一个 RefCell，此时同一个值会被加多次。
/// 提示：`cell.borrow_mut()` 返回可变守卫，用 `*` 修改它指向的值。
pub fn bump_all(cells: &[Rc<RefCell<i32>>]) {
    for cell in cells {
        *cell.borrow_mut() += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_strong_references() {
        assert_eq!(strong_count_with_clones(0), 1);
        assert_eq!(strong_count_with_clones(3), 4);
    }

    #[test]
    fn shared_cell_is_bumped_per_handle() {
        let a = Rc::new(RefCell::new(1));
        let b = Rc::clone(&a);
        bump_all(&[a.clone(), b.clone()]);
        assert_eq!(*a.borrow(), 3);
        assert_eq!(*b.borrow(), 3);
    }
}
