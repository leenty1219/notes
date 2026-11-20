//! # c20_safe_wrapper：用 unsafe 实现"安全抽象"（重写 split_at_mut）
//!
//! 运行：`cargo run -p lab --bin c20_safe_wrapper`
//!
//! 观察：
//! - 借用检查器不理解"同一个切片的两个不重叠区间"，所以 `split_at_mut` 必须在内部用 unsafe。
//! - 关键套路：**对外 API 是安全的**，不变量（`mid <= len`）在 unsafe 之前用 `assert!` 守住。
//! - 第二个例子：一个极小的"固定容量栈"，用 `MaybeUninit` + `Drop`，展示不变量与 `Drop` 的配合。
//!
//! 试着改改：
//! 1. 删掉 `assert!(mid <= len)`，调用 `my_split_at_mut(&mut v, 99)`：这是未定义行为（UB）。
//!    普通运行可能看似"正常"——这正是 UB 危险之处；用 Miri 才能确定性地抓到。
//! 2. 把 `from_raw_parts_mut(ptr.add(mid), len - mid)` 改成 `len - mid + 1`：越界，UB。
//! 3. 不用 unsafe，直接写 `(&mut s[..mid], &mut s[mid..])`：E0499（两次可变借用）。

use std::mem::MaybeUninit;
use std::slice;

fn my_split_at_mut<T>(s: &mut [T], mid: usize) -> (&mut [T], &mut [T]) {
    let len = s.len();
    let ptr = s.as_mut_ptr();
    assert!(mid <= len, "mid ({mid}) 越界，len = {len}"); // 守住不变量，再进 unsafe
    // SAFETY: 两段区间 [0, mid) 与 [mid, len) 不重叠，且都在原切片范围内；
    // 返回的生命周期绑定在 `s` 上，所以调用者不能同时再使用 `s`。
    unsafe {
        (
            slice::from_raw_parts_mut(ptr, mid),
            slice::from_raw_parts_mut(ptr.add(mid), len - mid),
        )
    }
}

/// 容量固定为 N 的栈，元素存放在未初始化数组里。
struct ArrayStack<T, const N: usize> {
    buf: [MaybeUninit<T>; N],
    len: usize, // 不变量：buf[..len] 已初始化，buf[len..] 未初始化
}

impl<T, const N: usize> ArrayStack<T, N> {
    fn new() -> Self {
        Self {
            buf: [const { MaybeUninit::uninit() }; N],
            len: 0,
        }
    }
    fn push(&mut self, v: T) -> Result<(), T> {
        if self.len == N {
            return Err(v);
        }
        self.buf[self.len].write(v);
        self.len += 1;
        Ok(())
    }
    fn pop(&mut self) -> Option<T> {
        if self.len == 0 {
            return None;
        }
        self.len -= 1;
        // SAFETY: 不变量保证 buf[len] 在 len 减一之前是已初始化的；读走后，它被视为未初始化
        Some(unsafe { self.buf[self.len].assume_init_read() })
    }
}

impl<T, const N: usize> Drop for ArrayStack<T, N> {
    fn drop(&mut self) {
        // MaybeUninit 不会自动 drop 内容，所以必须手动把已初始化部分 drop 掉，否则泄漏
        while self.pop().is_some() {}
    }
}

struct Noisy(&'static str);
impl Drop for Noisy {
    fn drop(&mut self) {
        println!("  drop {}", self.0);
    }
}

fn main() {
    println!("== 1. split_at_mut ==");
    let mut v = vec![1, 2, 3, 4, 5, 6];
    let (a, b) = my_split_at_mut(&mut v, 2);
    a[0] = 100;
    b[0] = 300;
    println!("  a={a:?} b={b:?}");
    println!("  v={v:?}");
    let (l, r) = my_split_at_mut(&mut v, 6);
    println!("  mid==len 也合法: l.len={} r.len={}", l.len(), r.len());

    println!("== 2. 越界会 panic（安全抽象守住了不变量；stderr 里那行 panicked 是预期的）==");
    let res = std::panic::catch_unwind(|| {
        let mut v = vec![1, 2, 3];
        let _ = my_split_at_mut(&mut v, 99);
    });
    println!("  catch_unwind -> is_err = {}", res.is_err());

    println!("== 3. ArrayStack：不变量 + Drop ==");
    let mut st: ArrayStack<Noisy, 2> = ArrayStack::new();
    st.push(Noisy("a")).ok();
    st.push(Noisy("b")).ok();
    if let Err(rejected) = st.push(Noisy("c")) {
        println!("  满了，退回 {}", rejected.0);
    } // rejected 在此被 drop
    let top = st.pop();
    println!("  弹出 {:?}", top.as_ref().map(|n| n.0));
    drop(top);
    println!("  离开作用域，栈里剩下的会被 Drop 实现清理 ↓");
}
