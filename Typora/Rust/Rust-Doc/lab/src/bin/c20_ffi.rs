//! # c20_ffi：Rust ⇄ C 互调（extern "C"）
//!
//! 运行：`cargo run -p lab --bin c20_ffi`
//!
//! 观察：
//! - 2024 edition 里外部块必须写 `unsafe extern "C" { ... }`，里面的函数可标 `safe` / `unsafe`。
//! - 调用 libc 的 `abs`（纯函数，可标 `safe`）、`strlen`（要求有效 C 字符串，只能 `unsafe`）、
//!   `qsort`（带 Rust 写的回调 `extern "C" fn`）。
//! - `CString`（Rust 拥有，末尾带 \0）与 `CStr`（借用视图）的转换。
//! - `#[repr(C)]`：保证字段顺序/布局和 C 一致；Rust 默认布局不保证。
//! - `#[unsafe(no_mangle)]`（2024 新写法）：导出给 C/Swift 调用的符号，这里只演示"自己调自己"。
//!
//! 试着改改：
//! 1. 把 `pub safe fn abs` 的 `safe` 去掉，直接 `abs(-3)`：E0133。
//! 2. 把 `#[unsafe(no_mangle)]` 写成旧的 `#[no_mangle]`：2024 edition 报错（"unsafe attribute used without unsafe"）。
//! 3. 给 `CString::new("a\0b")`：返回 Err（内部不能含 \0）。
//! 4. 去掉 `Point` 上的 `#[repr(C)]`，字段顺序/对齐不再保证（`size_of` 可能不变，但跨语言就不安全了）。

use std::ffi::{CStr, CString, c_char, c_int, c_void};
use std::mem::{align_of, size_of};

// 2024：外部块本身必须是 unsafe extern。
unsafe extern "C" {
    // safe：我（声明者）担保任何 c_int 入参都没有内存安全问题
    pub safe fn abs(x: c_int) -> c_int;
    // 默认（或写 unsafe）：调用者要保证指针有效且以 \0 结尾
    pub unsafe fn strlen(s: *const c_char) -> usize;
    pub unsafe fn qsort(
        base: *mut c_void,
        n: usize,
        size: usize,
        cmp: extern "C" fn(*const c_void, *const c_void) -> c_int,
    );
}

// Rust 写的回调，用 C 调用约定，传给 qsort
extern "C" fn cmp_i32(a: *const c_void, b: *const c_void) -> c_int {
    // SAFETY: qsort 保证传来的是指向数组元素（i32）的有效指针
    let (a, b) = unsafe { (*(a as *const i32), *(b as *const i32)) };
    a.cmp(&b) as c_int
}

// 导出给 C / Swift：符号名不被改写。2024 要求写成 #[unsafe(no_mangle)]
#[unsafe(no_mangle)]
pub extern "C" fn rust_add(a: i32, b: i32) -> i32 {
    a + b
}

#[repr(C)]
struct Point {
    x: u8,
    y: u32,
    z: u8,
}
// 对比：默认布局，编译器可以重排字段来省空间
struct PointRust {
    #[allow(dead_code)]
    x: u8,
    #[allow(dead_code)]
    y: u32,
    #[allow(dead_code)]
    z: u8,
}

fn main() {
    println!("== 1. 调用 libc::abs（safe 声明）==");
    println!("  abs(-42) = {}", abs(-42));

    println!("== 2. CString -> strlen ==");
    let c = CString::new("你好 Rust").unwrap();
    let n = unsafe { strlen(c.as_ptr()) };
    println!(
        "  strlen = {n}（UTF-8 字节数，不是字符数；字符数 {}）",
        "你好 Rust".chars().count()
    );
    println!(
        "  CString::new(\"a\\0b\") = {:?}",
        CString::new("a\0b").is_err()
    );

    println!("== 3. C 字符串回到 Rust：CStr ==");
    let back: &CStr = unsafe { CStr::from_ptr(c.as_ptr()) };
    println!("  to_str = {:?}", back.to_str());
    println!("  可以直接写 C 字符串字面量: {:?}", c"literal");

    println!("== 4. qsort + Rust 回调 ==");
    let mut v = [5, 1, 4, 2, 3];
    unsafe { qsort(v.as_mut_ptr().cast(), v.len(), size_of::<i32>(), cmp_i32) };
    println!("  排序后 {v:?}");

    println!("== 5. 导出的符号可以像普通函数一样调用 ==");
    println!("  rust_add(2, 3) = {}", rust_add(2, 3));

    println!("== 6. repr(C) 布局 ==");
    println!(
        "  repr(C)  : size={} align={}（x,y,z 按声明顺序 + padding）",
        size_of::<Point>(),
        align_of::<Point>()
    );
    println!(
        "  默认布局 : size={}（编译器可重排字段以省空间）",
        size_of::<PointRust>()
    );
}
