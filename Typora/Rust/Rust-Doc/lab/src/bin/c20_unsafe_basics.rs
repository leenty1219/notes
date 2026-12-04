//! # c20_unsafe_basics：unsafe 的五种超能力（每个都演示一遍）
//!
//! 运行：`cargo run -p lab --bin c20_unsafe_basics`
//!
//! unsafe 不是"关掉检查"，而是"这里的正确性由我担保"。五种超能力：
//! 1. 解引用裸指针  2. 调用 unsafe 函数/方法  3. 访问或修改可变静态变量
//! 4. 实现 unsafe trait  5. 访问 union 的字段
//!
//! 观察：
//! - 创建裸指针是安全的，**解引用**才需要 unsafe。
//! - 2024 edition：unsafe fn 的函数体里也要再写 `unsafe {}`（lint `unsafe_op_in_unsafe_fn` 默认警告）。
//! - 2024 edition：`static mut` 不能再拿 `&`/`&mut` 引用（`static_mut_refs` 默认 deny），要用 `&raw mut`。
//! - `MaybeUninit`、`UnsafeCell`、`NonNull` 的最小用法。
//!
//! 试着改改：
//! 1. 把 `*p` 前的 `unsafe` 去掉：E0133。
//! 2. 在 `bump_counter` 里写 `COUNTER += 1;`（不加 unsafe）：E0133。
//! 3. 写 `let r = &COUNTER;`（static mut 引用）：2024 下 deny 级别 lint `static_mut_refs`。
//! 4. 把 `read_at` 里 unsafe 块删掉：warning `unsafe_op_in_unsafe_fn`。
//! 5. 在 Miri 下跑（`cargo +nightly miri run ...`，本机未装，见文档）：把 `read_at(&arr, 10)` 之类越界读取交给 Miri 抓。

use std::cell::UnsafeCell;
use std::mem::MaybeUninit;
use std::ptr::NonNull;

// ---- 3. 可变静态变量 ----
static mut COUNTER: u32 = 0;

fn bump_counter() -> u32 {
    // SAFETY: 本程序单线程，没有别的线程同时访问 COUNTER。
    // &raw mut 直接拿裸指针，不产生 &mut 引用（避免 static_mut_refs）。
    unsafe {
        let p = &raw mut COUNTER;
        *p += 1;
        *p
    }
}

// ---- 2. unsafe fn：调用者必须保证 idx < slice.len() ----
/// # Safety
/// `idx` 必须小于 `s.len()`。
unsafe fn read_at(s: &[i32], idx: usize) -> i32 {
    // 2024: unsafe fn 体内也要显式 unsafe 块，把"危险点"圈出来
    unsafe { *s.as_ptr().add(idx) }
}

// ---- 4. unsafe trait：实现者承诺某种编译器无法检查的性质 ----
/// # Safety
/// 实现者保证该类型的所有位模式都是合法值（可以被随意"当字节读"）。
unsafe trait PlainBytes {}
unsafe impl PlainBytes for u32 {}
unsafe impl PlainBytes for [u8; 4] {}

fn as_bytes<T: PlainBytes>(t: &T) -> &[u8] {
    // SAFETY: T: PlainBytes 保证没有 padding / 非法位模式；长度取 size_of::<T>
    unsafe { std::slice::from_raw_parts(t as *const T as *const u8, size_of::<T>()) }
}

// ---- 5. union ----
#[repr(C)]
union IntOrFloat {
    i: u32,
    f: f32,
}

// ---- UnsafeCell：内部可变性的根基（Cell/RefCell/Mutex 都建立在它之上）----
struct MyCell<T> {
    v: UnsafeCell<T>,
}
impl<T: Copy> MyCell<T> {
    fn new(v: T) -> Self {
        Self {
            v: UnsafeCell::new(v),
        }
    }
    fn get(&self) -> T {
        // SAFETY: MyCell 不是 Sync，且从不借出内部引用，所以不会有并发/别名
        unsafe { *self.v.get() }
    }
    fn set(&self, v: T) {
        unsafe { *self.v.get() = v }
    }
}

#[derive(Debug)]
#[repr(u8)]
#[allow(dead_code)] // 变体只通过 transmute 构造
enum Color {
    Red = 0,
    Green = 1,
    Blue = 2,
}

fn main() {
    println!("== 1. 裸指针 ==");
    let mut num = 5;
    let r1 = &num as *const i32; // 创建：安全
    let r2 = &mut num as *mut i32;
    println!(
        "  r1 = {r1:p}, r2 = {r2:p} (同一地址 {})",
        std::ptr::eq(r1, r2)
    );
    unsafe {
        *r2 += 1; // 解引用：unsafe
        println!("  *r1 = {}", *r1);
    }
    // 任意地址的指针可以造出来，但解引用就是未定义行为 —— 这里只打印地址，不解引用
    let bad = 0x1234usize as *const i32;
    println!("  随便造的指针 {bad:p}，is_null = {}", bad.is_null());
    let null: *const i32 = std::ptr::null();
    println!(
        "  null.is_null = {}, null.as_ref() = {:?}",
        null.is_null(),
        unsafe { null.as_ref() }
    );

    println!("== 1b. 指针算术 ==");
    let arr = [10, 20, 30, 40];
    let p = arr.as_ptr();
    unsafe {
        println!(
            "  p[0]={} p.add(2)={} p.add(3).sub(1)={}",
            *p,
            *p.add(2),
            *p.add(3).sub(1)
        );
        // offset_from：两个指针之间隔了几个元素
        println!("  距离 = {}", p.add(3).offset_from(p));
    }
    let s = unsafe { std::slice::from_raw_parts(p.add(1), 2) };
    println!("  from_raw_parts(p+1, 2) = {s:?}");

    println!("== 2. unsafe fn ==");
    println!("  read_at(&arr, 2) = {}", unsafe { read_at(&arr, 2) });

    println!("== 3. static mut ==");
    bump_counter();
    bump_counter();
    println!("  COUNTER = {}", bump_counter());

    println!("== 4. unsafe trait ==");
    println!("  0x01020304u32 的字节 = {:?}", as_bytes(&0x0102_0304u32));

    println!("== 5. union ==");
    let u = IntOrFloat { f: 1.0 };
    println!(
        "  1.0f32 的位模式 = {:#010x}（读 union 字段要 unsafe）",
        unsafe { u.i }
    );
    println!(
        "  等价的安全写法: {:#010x} = 1.0f32.to_bits()",
        1.0f32.to_bits()
    );

    println!("== 6. MaybeUninit：延迟初始化 ==");
    let mut slots: [MaybeUninit<String>; 3] = [const { MaybeUninit::uninit() }; 3];
    for (i, slot) in slots.iter_mut().enumerate() {
        slot.write(format!("item{i}"));
    }
    // SAFETY: 三个都已 write
    let strs: [String; 3] = slots.map(|s| unsafe { s.assume_init() });
    println!("  {strs:?}");

    println!("== 7. UnsafeCell 与 MyCell ==");
    let c = MyCell::new(1);
    c.set(c.get() + 41);
    println!("  MyCell = {}", c.get());

    println!("== 8. NonNull ==");
    let mut x = 7;
    let mut nn = NonNull::from(&mut x); // 保证非空 + 协变；Option<NonNull<T>> 与裸指针同大小
    unsafe { *nn.as_mut() += 1 };
    println!(
        "  x = {x}, size_of::<Option<NonNull<i32>>>() = {} (空指针优化)",
        size_of::<Option<NonNull<i32>>>()
    );

    println!("== 9. transmute（能不用就不用）==");
    // f32 <-> u32 用 transmute 会触发 lint `unnecessary_transmutes`，请用 to_bits/from_bits。
    // 真正需要 transmute 的场景很少，例如把整数还原成 repr(u8) 枚举（前提：值必须合法！）
    let c: Color = unsafe { std::mem::transmute(1u8) };
    println!("  1u8 -> {c:?}（若传 9u8 就是 UB：枚举没有 9 这个变体）");
}
