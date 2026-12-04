//! # c05_layout_repr：结构体在内存里长什么样（size_of / align_of / repr 预览）
//!
//! 运行：`cargo run -p lab --bin c05_layout_repr`
//!
//! ## 观察什么
//! - 默认的 `repr(Rust)` 允许编译器重排字段以减少填充；`repr(C)` 严格按声明顺序，会有 padding。
//! - 同样的三个字段（u8, u32, u8），repr(Rust) 是 8 字节，repr(C) 是 12 字节。
//! - 零大小类型（ZST）：空结构体、`()`、`[T; 0]` 都是 0 字节。
//! - `repr(transparent)`、`repr(packed)`、`repr(align(N))`、`repr(u8)` 各自的用途。
//! - `offset_of!` 可以直接量出字段偏移量。
//!
//! ## 试着改改
//! 1. 调换 `Mixed` 结构体里字段的声明顺序，观察 repr(C) 版本大小变化。
//! 2. 给 `Packed` 的字段取引用：`let r = &p.b;` → E0793（reference to packed field is unaligned）。
//! 3. 给 `#[repr(u8)] enum` 增加超过 255 个变体或写 `= 300` → E0081 / 溢出错误。
//! 4. 给 `Wrapper` 加第二个非 ZST 字段并保留 `repr(transparent)` → E0690。

use std::mem::{align_of, offset_of, size_of};

fn step(n: u32, title: &str) {
    println!("\n── 步骤 {n}：{title} ──");
}

/// 默认布局：编译器可以任意重排字段（不保证稳定，也不要依赖）。
#[allow(dead_code)]
struct RustLayout {
    a: u8,
    b: u32,
    c: u8,
}

/// repr(C)：和 C 完全一致：按声明顺序摆放，必要时插入 padding。FFI 必备。
#[allow(dead_code)]
#[repr(C)]
struct CLayout {
    a: u8, // 偏移 0
    // 3 字节 padding
    b: u32, // 偏移 4
    c: u8,  // 偏移 8
            // 3 字节尾部 padding（让数组元素对齐）
}

/// 手工把大字段放前面，repr(C) 也能很紧凑。
#[allow(dead_code)]
#[repr(C)]
struct CSorted {
    b: u32,
    a: u8,
    c: u8,
}

/// repr(packed)：去掉所有 padding，但字段可能未对齐；取引用是错误（E0793）。
#[allow(dead_code)]
#[repr(C, packed)]
struct Packed {
    a: u8,
    b: u32,
    c: u8,
}

/// repr(align(64))：强制按缓存行对齐（避免伪共享）。
#[allow(dead_code)]
#[repr(align(64))]
struct CacheLine(u8);

/// repr(transparent)：单字段包装，ABI 与内部类型完全相同。newtype 常用。
#[repr(transparent)]
struct Meters(f64);

/// 空结构体：零大小类型（ZST）。
struct Empty;

/// 指定枚举判别值的底层整数类型。
#[derive(Debug, Clone, Copy)]
#[repr(u8)]
enum Opcode {
    Nop = 0,
    Load = 0x10,
    Store = 0x11,
}

#[allow(dead_code)]
enum Shape {
    Circle(f64),
    Rect(f64, f64),
    Unit,
}

fn main() {
    println!("=== 内存布局 ===");

    step(1, "基本类型的 size / align");
    println!(
        "  u8={}/{}  u16={}/{}  u32={}/{}  u64={}/{}  u128={}/{}",
        size_of::<u8>(),
        align_of::<u8>(),
        size_of::<u16>(),
        align_of::<u16>(),
        size_of::<u32>(),
        align_of::<u32>(),
        size_of::<u64>(),
        align_of::<u64>(),
        size_of::<u128>(),
        align_of::<u128>()
    );
    println!(
        "  f32={}  f64={}  bool={}  char={}（char 是 4 字节 Unicode 标量值）",
        size_of::<f32>(),
        size_of::<f64>(),
        size_of::<bool>(),
        size_of::<char>()
    );
    println!(
        "  usize={}（和指针一样宽）  &u8={}  &[u8]={}  &dyn Trait={}",
        size_of::<usize>(),
        size_of::<&u8>(),
        size_of::<&[u8]>(),
        size_of::<&dyn std::fmt::Debug>()
    );
    println!("  （格式 size/align；align 表示「地址必须是它的倍数」）");

    step(2, "repr(Rust) 会重排，repr(C) 保持顺序");
    println!(
        "  RustLayout {{u8,u32,u8}}  size = {}, align = {}",
        size_of::<RustLayout>(),
        align_of::<RustLayout>()
    );
    println!(
        "  CLayout    {{u8,u32,u8}}  size = {}, align = {}",
        size_of::<CLayout>(),
        align_of::<CLayout>()
    );
    println!(
        "  CSorted    {{u32,u8,u8}}  size = {}",
        size_of::<CSorted>()
    );
    println!(
        "  Packed     {{u8,u32,u8}}  size = {}（没有 padding，但字段未对齐）",
        size_of::<Packed>()
    );
    println!("  → 想省内存：把大字段放前面，或者干脆让编译器重排（默认就是）。");

    step(3, "offset_of!：直接量字段偏移（Rust 1.77 起稳定）");
    println!(
        "  CLayout.a 偏移 {}，b 偏移 {}，c 偏移 {}",
        offset_of!(CLayout, a),
        offset_of!(CLayout, b),
        offset_of!(CLayout, c)
    );
    println!(
        "  Packed.a 偏移 {}，b 偏移 {}，c 偏移 {}",
        offset_of!(Packed, a),
        offset_of!(Packed, b),
        offset_of!(Packed, c)
    );

    step(4, "align(N) / transparent / ZST");
    println!(
        "  CacheLine(u8)  size = {}, align = {}（被撑到 64）",
        size_of::<CacheLine>(),
        align_of::<CacheLine>()
    );
    println!(
        "  Meters(f64)    size = {}（repr(transparent)，与 f64 一样）",
        size_of::<Meters>()
    );
    println!(
        "  Empty / () / [u8;0]  size = {} / {} / {}",
        size_of::<Empty>(),
        size_of::<()>(),
        size_of::<[u8; 0]>()
    );
    println!("  Vec<()> 不占元素空间——ZST 在 HashSet<T> = HashMap<T, ()> 这类设计里很有用");

    step(5, "枚举：repr(u8) 与默认大小");
    println!(
        "  Opcode(repr(u8)) size = {}；Load as u8 = {:#04x}，Store as u8 = {:#04x}，Nop as u8 = {}",
        size_of::<Opcode>(),
        Opcode::Load as u8,
        Opcode::Store as u8,
        Opcode::Nop as u8
    );
    println!(
        "  Shape(Circle f64 | Rect f64,f64 | Unit) size = {}（16 字节载荷 + 判别标签 → 24）",
        size_of::<Shape>()
    );
    println!(
        "  Option<u32> = {}，Option<u64> = {}，Option<bool> = {}（bool 有多余位，可以藏下 None）",
        size_of::<Option<u32>>(),
        size_of::<Option<u64>>(),
        size_of::<Option<bool>>()
    );

    step(
        6,
        "数组元素大小 = 带 padding 的 size，所以 size 总是 align 的整数倍",
    );
    println!(
        "  [CLayout; 3] size = {}（= 3 × 12）",
        size_of::<[CLayout; 3]>()
    );
    println!("  [RustLayout; 3] size = {}", size_of::<[RustLayout; 3]>());

    println!("\n=== 结束：更多讨论见 docs/ch05-structs.md 与 x05-debugging-and-performance.md ===");
}
