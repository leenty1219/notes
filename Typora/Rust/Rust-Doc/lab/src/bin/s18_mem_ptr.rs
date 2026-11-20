//! # s18_mem_ptr：std::mem、std::ptr、niche 优化与大小表
//!
//! 运行：`cargo run -p lab --bin s18_mem_ptr`
//! 观察：
//!   - 常见类型的 `size_of` / `align_of`（本机 arm64；64 位平台上指针 8 字节）。
//!   - `Option<Box<T>>`、`Option<&T>`、`Option<NonZeroU32>` 与原类型同大小：niche 优化。
//!   - `mem::take/replace/swap` 在 `&mut` 后面搬运值而不违反所有权规则。
//!   - `ManuallyDrop`、`mem::forget`、`needs_drop`、`discriminant`。
//!   - `ptr::eq` 比较「是不是同一个对象」；裸指针读写必须 unsafe。
//!
//! 试着改改：
//! 1. 把 `Reordered` 改成 `#[repr(C)]`，看 size 从 8 变成 12（字段按声明顺序放，不重排）。
//! 2. 去掉 `unsafe` 块，直接 `*p = 5`（p 是 `*mut i32`）：E0133 dereference of raw pointer is unsafe。
//! 3. 把 `mem::forget(guard)` 换成普通 drop，观察 Drop 的打印出现。
//! 4. 写 `let v: Vec<i32> = Vec::new(); let w = v; println!("{:?}", v);`：E0382，理解为什么 `mem::take` 存在。
//! 5. 给 `std::mem::transmute::<u32, u64>(1)` ：E0512 cannot transmute between types of different sizes。

use std::cell::Cell;
use std::mem::{self, ManuallyDrop, align_of, size_of, size_of_val};
use std::num::NonZeroU32;
use std::ptr::{self, NonNull};
use std::rc::Rc;

#[allow(dead_code)]
struct Reordered {
    a: u8,
    b: u32,
    c: u8,
}
#[allow(dead_code)]
#[repr(C)]
struct CLayout {
    a: u8,
    b: u32,
    c: u8,
}
#[allow(dead_code)]
enum Msg {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
}
#[allow(dead_code)]
enum Small {
    A,
    B,
    C,
}

#[allow(dead_code)]
#[derive(Debug)]
#[repr(u8)]
enum Color {
    Red = 0,
    Green = 1,
    Blue = 2,
}

struct Loud(&'static str);
impl Drop for Loud {
    fn drop(&mut self) {
        println!("  Drop 被调用：{}", self.0);
    }
}

macro_rules! sz {
    ($($t:ty),+ $(,)?) => {$(
        println!("  {:<28} size = {:>3}  align = {}", stringify!($t), size_of::<$t>(), align_of::<$t>());
    )+};
}

#[derive(Debug, Default)]
struct State {
    buf: Vec<u8>,
    name: String,
}

fn main() {
    println!("== 1. 基本类型与复合类型的大小（本机实测） ==");
    sz!(
        u8,
        u16,
        u32,
        u64,
        u128,
        usize,
        i128,
        f32,
        f64,
        bool,
        char,
        ()
    );
    sz!(
        &u8,
        &str,
        &[u8],
        &dyn std::fmt::Debug,
        Box<u8>,
        Box<[u8]>,
        Box<dyn std::fmt::Debug>
    );
    sz!(
        String,
        Vec<u8>,
        Option<u8>,
        Option<u32>,
        Option<u64>,
        [u8; 5],
        [u32; 3],
        (u8, u32),
        (u8, u32, u8)
    );
    sz!(
        Rc<u8>,
        std::sync::Arc<u8>,
        std::cell::RefCell<u8>,
        Cell<u8>,
        std::sync::Mutex<u32>,
        std::time::Duration,
        std::time::Instant
    );
    sz!(
        Reordered,
        CLayout,
        Msg,
        Small,
        Option<Small>,
        std::cmp::Ordering,
        Option<std::cmp::Ordering>
    );
    println!(
        "  size_of_val(&[1u16; 5]) = {}；size_of_val(\"héllo\") = {}（字节数，不是字符数）",
        size_of_val(&[1u16; 5]),
        size_of_val("héllo")
    );
    println!(
        "  size_of_val(&[1u8,2,3][..]) = {}（切片：运行时才知道）",
        size_of_val(&[1u8, 2, 3][..])
    );

    println!("\n== 2. niche 优化：Option 不额外占空间 ==");
    sz!(
        Box<i32>,
        Option<Box<i32>>,
        &i32,
        Option<&i32>,
        NonZeroU32,
        Option<NonZeroU32>,
        Option<String>,
        Option<Vec<i32>>
    );
    println!(
        "  Option<bool> = {}, Option<char> = {}, Option<Option<bool>> = {}",
        size_of::<Option<bool>>(),
        size_of::<Option<char>>(),
        size_of::<Option<Option<bool>>>()
    );
    println!("  Option<u32> 却要 8 字节：u32 的每个位模式都合法，没有「空位」可借，只能另加标签");

    println!("\n== 3. take / replace / swap：在 &mut 后面搬走值 ==");
    let mut s = State {
        buf: vec![1, 2, 3],
        name: "alice".into(),
    };
    let old_buf = mem::take(&mut s.buf); // 留下 Default（空 Vec），取走原值
    println!("take 后：old_buf = {:?}, s.buf = {:?}", old_buf, s.buf);
    let old_name = mem::replace(&mut s.name, "bob".to_string()); // 留下指定的新值
    println!("replace 后：old = {old_name}, now = {}", s.name);
    let (mut a, mut b) = (String::from("A"), String::from("B"));
    mem::swap(&mut a, &mut b);
    println!("swap 后：a = {a}, b = {b}");
    let whole = mem::take(&mut s); // 整个结构体（需要 Default）
    println!("整体 take：whole = {:?}, s = {:?}", whole, s);
    // 典型用途：把 self 里的枚举/Option 状态取出再换成新状态
    let mut slot = Some(String::from("payload"));
    let taken = slot.take(); // Option::take 本质就是 mem::take
    println!("Option::take: {:?} / {:?}", taken, slot);

    println!("\n== 4. drop / forget / ManuallyDrop ==");
    let g1 = Loud("g1");
    drop(g1); // 立即析构（drop 就是个拿走所有权的空函数）
    println!("  g1 已被提前 drop");
    let g2 = Loud("g2：被 forget，永远不会打印 Drop");
    mem::forget(g2); // 泄漏：安全，但不会运行析构
    let mut g3 = ManuallyDrop::new(Loud("g3：ManuallyDrop，手动 drop"));
    println!("  g3 仍可通过 Deref 访问：{}", g3.0);
    // SAFETY: g3 之后不再使用，且只 drop 一次
    unsafe { ManuallyDrop::drop(&mut g3) };
    println!(
        "  needs_drop::<String>() = {}, needs_drop::<u32>() = {}, needs_drop::<Vec<u8>>() = {}",
        mem::needs_drop::<String>(),
        mem::needs_drop::<u32>(),
        mem::needs_drop::<Vec<u8>>()
    );

    println!("\n== 5. discriminant：不关心载荷，只比较「是哪个变体」 ==");
    let m1 = Msg::Move { x: 1, y: 2 };
    let m2 = Msg::Move { x: 9, y: 9 };
    let m3 = Msg::Write("hi".into());
    println!(
        "m1 与 m2 同变体？{}；m1 与 m3 同变体？{}",
        mem::discriminant(&m1) == mem::discriminant(&m2),
        mem::discriminant(&m1) == mem::discriminant(&m3)
    );

    println!("\n== 6. ptr::eq：是不是同一个对象（而不是值相等） ==");
    let x = String::from("same");
    let y = String::from("same");
    let rx1 = &x;
    let rx2 = &x;
    println!(
        "x == y ? {}（值相等）；ptr::eq(&x, &y) ? {}；ptr::eq(rx1, rx2) ? {}",
        x == y,
        ptr::eq(&x, &y),
        ptr::eq(rx1, rx2)
    );
    let a1 = Rc::new(5);
    let a2 = Rc::clone(&a1);
    let a3 = Rc::new(5);
    println!(
        "Rc::ptr_eq(a1, a2) = {}；Rc::ptr_eq(a1, a3) = {}",
        Rc::ptr_eq(&a1, &a2),
        Rc::ptr_eq(&a1, &a3)
    );

    println!("\n== 7. 裸指针基本功（读写要 unsafe，创建不用） ==");
    let mut n = 10;
    let p: *mut i32 = &mut n; // 引用 → 裸指针（隐式转换）
    let q = p as *const i32;
    println!(
        "p.is_null() = {}, ptr::null::<i32>().is_null() = {}",
        p.is_null(),
        ptr::null::<i32>().is_null()
    );
    // SAFETY: p 指向存活的局部变量 n，没有别的引用同时使用它
    unsafe {
        *p += 5;
        println!("*q = {}", *q);
        ptr::write(p, 100); // 覆盖写，不 drop 旧值
        println!("ptr::read(q) = {}", ptr::read(q)); // 按位复制读出
    }
    let arr = [10, 20, 30, 40];
    let ap = arr.as_ptr();
    // SAFETY: 偏移 2 仍在数组范围内
    println!("ap.add(2) 指向 {}", unsafe { *ap.add(2) });
    let mut dst = [0; 4];
    // SAFETY: 两块内存不重叠，长度足够，i32 是 Copy
    unsafe { ptr::copy_nonoverlapping(arr.as_ptr(), dst.as_mut_ptr(), 4) };
    println!("copy_nonoverlapping 后 dst = {:?}", dst);
    // SAFETY: 同一数组内重叠搬移，用 copy（相当于 memmove）
    unsafe { ptr::copy(dst.as_ptr(), dst.as_mut_ptr().add(1), 3) };
    println!("copy 重叠搬移后 dst = {:?}", dst);
    let nn: NonNull<i32> = NonNull::from(&mut n); // 保证非空的指针；Option<NonNull<T>> 与 *mut T 同大小
    // SAFETY: nn 来自有效的 &mut n
    println!("NonNull 读 = {}", unsafe { *nn.as_ptr() });
    #[repr(C, packed)]
    struct Packed {
        a: u8,
        b: u32,
    }
    let pk = Packed { a: 1, b: 2 };
    // packed 的字段不能直接引用（可能未对齐）；用 addr_of! 取裸指针 + read_unaligned
    let bp = ptr::addr_of!(pk.b);
    // SAFETY: bp 指向 pk.b，有效但可能未对齐 → 用 read_unaligned
    println!(
        "packed: size = {}, a = {}, b = {}",
        size_of::<Packed>(),
        pk.a,
        unsafe { bp.read_unaligned() }
    );

    println!("\n== 8. Box::into_raw / from_raw、leak ==");
    let bx = Box::new(String::from("boxed"));
    let raw = Box::into_raw(bx); // 放弃所有权，不会自动释放
    // SAFETY: raw 来自 into_raw 且只还原一次
    let back = unsafe { Box::from_raw(raw) };
    println!("from_raw 还原：{back}");
    // 仅演示 API 行为：leak 故意不释放内存，换来 &'static mut。
    // 不要用它来「绕过」生命周期报错——那是把所有权问题变成进程级内存增长；
    // 正当用途是程序全程存活的单例/配置（更推荐 OnceLock/LazyLock）。
    let leaked: &'static mut String =
        Box::leak(Box::new(String::from("永不释放，得到 &'static mut")));
    leaked.push('!');
    println!("leak：{leaked}");

    println!("\n== 9. transmute（极度危险）与更安全的替代 ==");
    // 合法用途之一：把「已验证范围」的整数变成 #[repr(u8)] 枚举。但枚举没有的值 → 未定义行为！
    // 更安全的做法是写一个 TryFrom<u8>（match），或用 num_enum 等 crate 生成。
    let n: u8 = std::hint::black_box(1);
    // SAFETY: n 取值 1，是 Color 的合法判别值（0..=2）
    let c: Color = unsafe { mem::transmute::<u8, Color>(n) };
    println!("transmute::<u8, Color>(1) = {:?}", c);
    println!(
        "u32 ↔ [u8; 4] / f32 ↔ u32 这类转换不要用 transmute：用 to_ne_bytes / to_bits（clippy 与 rustc 都会提醒）"
    );
    println!(
        "mem::zeroed::<u64>() = {}（只对「全零合法」的类型安全）",
        unsafe { mem::zeroed::<u64>() }
    );
    println!("MaybeUninit 见 x02 文档：未初始化内存的唯一正确入口");
    let mut mu = mem::MaybeUninit::<u32>::uninit();
    mu.write(7);
    // SAFETY: 上一行已初始化
    println!("MaybeUninit::assume_init = {}", unsafe { mu.assume_init() });

    println!("\n== 10. hint ==");
    let r = std::hint::black_box(21) * 2; // 阻止编译器把输入当常量优化掉（基准测试用）
    println!("black_box(21) * 2 = {r}");
    std::hint::spin_loop(); // 自旋等待的 CPU 提示（arm64 上是 yield 指令）
}
