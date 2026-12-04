//! 反模式陈列馆: 每个反模式 (`bad_*`) 旁边放它的改正版 (`good_*`)，输出里并排讲解。
//!
//! 运行: `cargo run -p lab --bin i21_antipatterns`
//!
//! 观察输出: 每一节 `== N. 名称 ==` 先打印"反例"的结果，再打印"正例"的结果，
//! 并说明哪个 clippy lint 会抓这个问题 (lint 名字、所在分组、默认级别见 x01 §15 的表)。
//!
//! 反例函数上都带着 `#[allow(clippy::xxx)]`，并写明"这是故意的"。
//! **练习**: 删掉某个反例上的 `#[allow(..)]`，运行 `cargo clippy -p lab --bin i21_antipatterns`
//! 就能亲眼看到警告 (标 `[pedantic]` / `[restriction]` / `[nursery]` 的 lint 默认关闭，要加
//! `-- -W clippy::<lint 名>` 才会触发)。
//!
//! 试着改改:
//! 1. 删掉 `bad_ptr_arg` 上的 `#[allow(clippy::ptr_arg)]`: 警告 `writing `&Vec` instead of `&[_]` involves a new object ...`。
//! 2. 删掉 `bad_len_zero` 上的 `#[allow(clippy::len_zero)]`: 警告 `length comparison to zero`。
//! 3. 给 `Report` 新增方法 `fn add_len(&mut self, n: usize) { self.total_len += n; }`，
//!    再把 `good_split_borrow` 循环体里的 `self.total_len += l.len();` 改成 `self.add_len(l.len());`:
//!    E0502 cannot borrow `*self` as mutable because it is also borrowed as immutable。
//!    这正是人们最常用 `.clone()` 糊住的场合; 正解见 `good_mem_take` (把数据搬出来再遍历)。
//! 4. 在 `section_stringly` 里把 `good_enum_mode(Mode::Slow)` 拼错成 `Mode::Slowww`:
//!    E0599 no variant, associated function, or constant named `Slowww` found for enum `Mode` (编译期就发现)，
//!    对比 `bad_stringly("sloww")` 运行时悄悄返回 0。
//! 5. 在 `bad_forget` 里把 `std::mem::forget(guard);` 删掉: 输出多出一行 `drop Guard(forgotten)`，
//!    说明 forget 阻止了析构 (还会多一个 unused variable 警告)。

use std::any::Any;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};

// ===========================================================================
// 1. clone() 只为让借用检查器闭嘴
// ===========================================================================

#[derive(Default)]
struct Report {
    lines: Vec<String>,
    total_len: usize,
    pending: Vec<String>,
    processed: Vec<String>,
}

impl Report {
    fn process(&mut self, item: &str) {
        self.processed.push(item.to_uppercase());
    }

    // 反模式: 整个 Vec 克隆一份，只为在遍历时修改 self 的另一个字段。
    // clippy 默认不会抓它 (clippy::redundant_clone 在 nursery 组，且这里并不"多余")。
    fn bad_clone(&mut self) {
        let lines = self.lines.clone();
        for l in &lines {
            self.total_len += l.len();
        }
    }

    // 改正 1: 分字段借用 (split borrow)。`self.lines` 与 `self.total_len` 是不相交的字段，直接借即可。
    fn good_split_borrow(&mut self) {
        for l in &self.lines {
            self.total_len += l.len();
        }
    }

    // 反模式 (需要调用 &mut self 方法时的版本)
    fn bad_clone_pending(&mut self) {
        let pending = self.pending.clone();
        for p in &pending {
            self.process(p);
        }
        self.pending.clear();
    }

    // 改正 2: mem::take 把 Vec 整个"搬出来"，self.pending 变成空 Vec，没有任何复制。
    fn good_mem_take(&mut self) {
        for p in std::mem::take(&mut self.pending) {
            self.process(&p);
        }
    }
}

fn section_clone() {
    println!("== 1. clone() 糊借用检查器 ==");
    let mut r = Report {
        lines: vec!["ab".into(), "cde".into()],
        pending: vec!["x".into(), "y".into()],
        ..Default::default()
    };
    r.bad_clone();
    println!(
        "  bad_clone:        total_len = {} (多复制了一份 Vec<String>)",
        r.total_len
    );
    r.total_len = 0;
    r.good_split_borrow();
    println!("  good_split_borrow: total_len = {} (零复制)", r.total_len);
    r.bad_clone_pending();
    println!("  bad_clone_pending: processed = {:?}", r.processed);
    r.processed.clear();
    r.pending = vec!["x".into(), "y".into()];
    r.good_mem_take();
    println!(
        "  good_mem_take:     processed = {:?}, pending 剩 {}",
        r.processed,
        r.pending.len()
    );
}

// ===========================================================================
// 2. 字符串类型化 (stringly-typed)
// ===========================================================================

fn bad_stringly(mode: &str) -> u32 {
    // 拼错字符串编译器不知道: "sloww" 走了 _ 分支
    match mode {
        "fast" => 100,
        "slow" => 10,
        _ => 0,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mode {
    Fast,
    Slow,
}

impl Mode {
    fn parse(s: &str) -> Option<Mode> {
        match s {
            "fast" => Some(Mode::Fast),
            "slow" => Some(Mode::Slow),
            _ => None,
        }
    }
    fn speed(self) -> u32 {
        match self {
            Mode::Fast => 100,
            Mode::Slow => 10,
        }
    }
}

fn good_enum_mode(mode: Mode) -> u32 {
    mode.speed()
}

fn section_stringly() {
    println!("\n== 2. 字符串类型化 ==");
    println!(
        "  bad_stringly(\"sloww\") = {} (拼写错误悄悄变成 0)",
        bad_stringly("sloww")
    );
    println!(
        "  Mode::parse(\"sloww\")  = {:?} (在边界处就被拒绝)",
        Mode::parse("sloww")
    );
    println!(
        "  good_enum_mode(Mode::Slow) = {} (内部只流通 enum，拼错变量名是编译错误)",
        good_enum_mode(Mode::Slow)
    );
}

// ===========================================================================
// 3. 布尔参数
// ===========================================================================

#[allow(clippy::fn_params_excessive_bools)] // pedantic: 故意的反例
fn bad_bools(fill: bool, border: bool, shadow: bool, round: bool) -> String {
    format!("fill={fill} border={border} shadow={shadow} round={round}")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Fill {
    Solid,
    None,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Border {
    Thin,
    None,
}

#[derive(Debug, Clone, Copy)]
struct Style {
    fill: Fill,
    border: Border,
    shadow: bool,
    round: bool,
}

fn good_style(s: Style) -> String {
    format!(
        "fill={:?} border={:?} shadow={} round={}",
        s.fill, s.border, s.shadow, s.round
    )
}

fn section_bools() {
    println!("\n== 3. 布尔参数 ==");
    // 调用点完全看不出 true/false 各是什么意思，顺序传错也不会报错
    println!("  bad : {}", bad_bools(true, false, true, false));
    println!(
        "  good: {}",
        good_style(Style {
            fill: Fill::Solid,
            border: Border::None,
            shadow: true,
            round: false
        })
    );
    println!("  (good 的调用点自带文档; 也可以用 builder 或 bitflags)");
    let _ = Border::Thin;
    let _ = Fill::None;
}

// ===========================================================================
// 4. 下标循环
// ===========================================================================

#[allow(clippy::needless_range_loop)] // 故意的反例
fn bad_index_loop(v: &[i32]) -> i32 {
    let mut sum = 0;
    for i in 0..v.len() {
        sum += v[i];
    }
    sum
}

fn good_iter(v: &[i32]) -> i32 {
    v.iter().sum()
}

fn section_index_loop() {
    println!("\n== 4. 下标循环 vs 迭代器 ==");
    let v = [1, 2, 3, 4];
    println!(
        "  bad  = {} (每次 v[i] 有边界检查，也容易写错范围)",
        bad_index_loop(&v)
    );
    println!(
        "  good = {} (迭代器: 没有越界可能，优化器通常能向量化)",
        good_iter(&v)
    );
    // 确实需要下标时: enumerate / zip，而不是 0..len
    for (i, x) in v.iter().enumerate().skip(2) {
        println!("  enumerate: v[{i}] = {x}");
    }
}

// ===========================================================================
// 5. &Vec<T> / &String 参数
// ===========================================================================

#[allow(clippy::ptr_arg)] // 故意的反例
fn bad_ptr_arg(v: &Vec<i32>, s: &String) -> usize {
    v.len() + s.len()
}

fn good_slice_arg(v: &[i32], s: &str) -> usize {
    v.len() + s.len()
}

fn section_ptr_arg() {
    println!("\n== 5. &Vec<T> / &String 参数 ==");
    let v = vec![1, 2, 3];
    let s = String::from("ab");
    println!("  bad  = {}", bad_ptr_arg(&v, &s));
    println!("  good = {} (同一调用写法)", good_slice_arg(&v, &s));
    // 区别在"能接受什么": 切片/字面量/数组只有 good 版本收得下
    println!(
        "  good 还能收数组和字面量: {}",
        good_slice_arg(&[1, 2], "xyz")
    );
    // bad_ptr_arg(&[1, 2], "xyz");  // E0308: 数组不是 &Vec，字面量不是 &String
}

// ===========================================================================
// 6. unwrap 满天飞
// ===========================================================================

#[allow(clippy::unwrap_used)] // restriction: 故意的反例
fn bad_unwrap(input: &str) -> u16 {
    input.parse::<u16>().unwrap() // 用户输入错了 => 整个程序 panic
}

fn good_parse(input: &str) -> Result<u16, std::num::ParseIntError> {
    input.parse()
}

fn section_unwrap() {
    println!("\n== 6. unwrap ==");
    println!("  bad_unwrap(\"80\")  = {}", bad_unwrap("80"));
    println!(
        "  good_parse(\"80x\") = {:?} (把决定权交给调用者)",
        good_parse("80x")
    );
    println!(
        "  bad_unwrap(\"80x\") 会 panic: `called `Result::unwrap()` on an `Err` value: ParseIntError {{ kind: InvalidDigit }}`"
    );
}

// ===========================================================================
// 7. Rc<RefCell<_>> 满天飞
// ===========================================================================

struct Counter {
    n: u32,
}

fn bad_shared(counter: Rc<RefCell<Counter>>) {
    counter.borrow_mut().n += 1;
}

fn good_exclusive(counter: &mut Counter) {
    counter.n += 1;
}

fn section_rc_refcell() {
    println!("\n== 7. Rc<RefCell<_>> 满天飞 ==");
    let shared = Rc::new(RefCell::new(Counter { n: 0 }));
    bad_shared(Rc::clone(&shared));
    bad_shared(Rc::clone(&shared));
    println!(
        "  bad : n = {} (借用规则推迟到运行时，重入时 panic)",
        shared.borrow().n
    );
    let mut owned = Counter { n: 0 };
    good_exclusive(&mut owned);
    good_exclusive(&mut owned);
    println!("  good: n = {} (&mut 由编译器检查，零开销)", owned.n);
}

// ===========================================================================
// 8. 多余的 Box
// ===========================================================================

#[allow(clippy::vec_box, clippy::box_collection, clippy::redundant_allocation)] // 故意的反例
struct BadBoxes {
    a: Vec<Box<u32>>,
    b: Box<Vec<u32>>,
    c: Box<String>,
    d: Box<Box<u32>>,
}

fn bad_boxes() -> BadBoxes {
    BadBoxes {
        a: vec![Box::new(1), Box::new(2)],
        b: Box::new(vec![1, 2]),
        c: Box::new(String::from("s")),
        d: Box::new(Box::new(3)),
    }
}

struct GoodBoxes {
    a: Vec<u32>,
    b: Vec<u32>,
    c: String,
    d: u32,
}

fn good_no_boxes() -> GoodBoxes {
    GoodBoxes {
        a: vec![1, 2],
        b: vec![1, 2],
        c: String::from("s"),
        d: 3,
    }
}

fn section_boxes() {
    println!("\n== 8. Vec<Box<T>> / Box<Vec<T>> / Box<String> / Box<Box<T>> ==");
    let BadBoxes { a, b, c, d } = bad_boxes();
    println!("  bad : {a:?} {b:?} {c:?} {d:?} (Vec/String 本来就在堆上，再 Box 一层只多一次间接)");
    {
        let g = good_no_boxes();
        println!("  good: {:?} {:?} {:?} {:?}", g.a, g.b, g.c, g.d);
    }
    println!("  Box<T> 的正当用途: 递归类型 (Box<Expr>)、trait 对象 (Box<dyn T>)、搬运超大值");
}

// ===========================================================================
// 9. 一组"风格类"小反模式
// ===========================================================================

#[allow(clippy::len_zero)] // 故意的反例
fn bad_len_zero(v: &[i32]) -> bool {
    v.len() == 0
}

#[allow(clippy::bool_comparison)] // 故意的反例
fn bad_bool_cmp(flag: bool) -> &'static str {
    if flag == true { "yes" } else { "no" }
}

#[allow(clippy::needless_return)] // 故意的反例
fn bad_return(x: i32) -> i32 {
    return x + 1;
}

#[allow(clippy::match_bool)] // pedantic: 故意的反例
fn bad_match_bool(flag: bool) -> &'static str {
    match flag {
        true => "on",
        false => "off",
    }
}

struct Settings {
    verbose: bool,
    retries: u32,
}

#[allow(clippy::derivable_impls)] // 故意的反例
impl Default for Settings {
    fn default() -> Self {
        Settings {
            verbose: false,
            retries: 0,
        }
    }
}

#[derive(Default)]
struct GoodSettings {
    verbose: bool,
    retries: u32,
}

#[allow(clippy::clone_on_copy)] // 故意的反例
fn bad_clone_copy(x: i32) -> i32 {
    x.clone()
}

#[allow(clippy::let_and_return)] // 故意的反例
fn bad_let_return(x: i32) -> i32 {
    let y = x * 2;
    y
}

#[allow(clippy::single_match)] // 故意的反例
fn bad_single_match(o: Option<i32>) -> i32 {
    let mut out = 0;
    match o {
        Some(v) => out = v,
        _ => (),
    }
    out
}

fn good_unwrap_or(o: Option<i32>) -> i32 {
    o.unwrap_or(0)
}

#[allow(clippy::redundant_closure)] // 故意的反例
fn bad_closure(v: &[&str]) -> Vec<usize> {
    v.iter().map(|s| s.len()).map(|n| double(n)).collect()
}

fn double(n: usize) -> usize {
    n * 2
}

fn section_style() {
    println!("\n== 9. 风格类小反模式 (clippy 的 style / complexity 组默认会抓) ==");
    let empty: Vec<i32> = Vec::new();
    println!(
        "  len() == 0      : bad={} good(is_empty)={}",
        bad_len_zero(&empty),
        empty.is_empty()
    );
    println!(
        "  flag == true    : bad={} good(if flag)={}",
        bad_bool_cmp(true),
        if true { "yes" } else { "no" }
    );
    println!(
        "  return x + 1;   : bad={} good(省略 return)={}",
        bad_return(1),
        1 + 1
    );
    println!(
        "  match bool      : bad={} good(if)={}",
        bad_match_bool(true),
        if true { "on" } else { "off" }
    );
    let (s, g) = (Settings::default(), GoodSettings::default());
    println!(
        "  手写 Default    : bad=({}, {}) good(#[derive(Default)])=({}, {})",
        s.verbose, s.retries, g.verbose, g.retries
    );
    println!("  Copy 类型 clone : bad={} good={}", bad_clone_copy(5), 5);
    println!(
        "  let y = ..; y   : bad={} good={}",
        bad_let_return(4),
        4 * 2
    );
    println!(
        "  单分支 match    : bad={} good(unwrap_or)={}",
        bad_single_match(Some(3)),
        good_unwrap_or(Some(3))
    );
    println!(
        "  冗余闭包        : bad={:?} good={:?}",
        bad_closure(&["ab"]),
        ["ab"]
            .iter()
            .map(|s| s.len())
            .map(double)
            .collect::<Vec<_>>()
    );
}

// ===========================================================================
// 10. 迭代器相关
// ===========================================================================

#[allow(clippy::map_clone)] // 故意的反例
fn bad_map_clone(v: &[String]) -> impl Iterator<Item = String> {
    v.iter().map(|x| x.clone())
}

fn good_cloned(v: &[String]) -> impl Iterator<Item = String> {
    v.iter().cloned()
}

#[allow(clippy::needless_collect)] // nursery: 故意的反例
fn bad_collect_then_iter(v: &[i32]) -> usize {
    let evens: Vec<&i32> = v.iter().filter(|n| **n % 2 == 0).collect();
    evens.len() // 先分配一个 Vec 只为数个数
}

fn good_count(v: &[i32]) -> usize {
    v.iter().filter(|n| **n % 2 == 0).count()
}

fn section_iterators() {
    println!("\n== 10. 迭代器小反模式 ==");
    let words = vec!["a".to_string(), "b".to_string()];
    println!(
        "  map(|x| x.clone()): bad={:?} good(.cloned())={:?}",
        bad_map_clone(&words).collect::<Vec<_>>(),
        good_cloned(&words).collect::<Vec<_>>()
    );
    println!(
        "  collect 后只取 len: bad={} good(.count())={}",
        bad_collect_then_iter(&[1, 2, 3, 4]),
        good_count(&[1, 2, 3, 4])
    );
}

// ===========================================================================
// 11. 字符串拼接
// ===========================================================================

#[allow(clippy::string_add_assign)] // pedantic: 故意的反例
fn bad_string_add(parts: &[&str]) -> String {
    let mut out = String::new();
    for p in parts {
        out = out + p; // 每次都重新绑定 (虽然会复用缓冲区，但读起来像 O(n^2))
    }
    out
}

fn good_push_str(parts: &[&str]) -> String {
    let mut out = String::new();
    for p in parts {
        out.push_str(p);
    }
    out
}

#[allow(clippy::useless_format)] // 故意的反例
fn bad_useless_format(s: &str) -> String {
    format!("{}", s)
}

fn section_strings() {
    println!("\n== 11. 字符串拼接与 format! ==");
    println!(
        "  bad_string_add   = {:?}",
        bad_string_add(&["a", "b", "c"])
    );
    println!("  good_push_str    = {:?}", good_push_str(&["a", "b", "c"]));
    println!(
        "  concat/join 更好 = {:?} / {:?}",
        ["a", "b", "c"].concat(),
        ["a", "b", "c"].join(",")
    );
    println!(
        "  bad_useless_format = {:?} (format!(\"{{}}\", s) 只是 s.to_string())",
        bad_useless_format("hi")
    );
}

// ===========================================================================
// 12. &*、as_ref 噪音
// ===========================================================================

fn takes_str(s: &str) -> usize {
    s.len()
}

#[allow(clippy::explicit_auto_deref)] // 故意的反例
fn bad_deref_noise(owned: &Rc<String>) -> usize {
    takes_str(&***owned)
}

#[allow(clippy::borrow_deref_ref)] // 故意的反例
fn bad_borrow_deref(s: &str) -> usize {
    takes_str(&*s)
}

fn good_auto_deref(owned: &Rc<String>) -> usize {
    takes_str(owned) // deref 强制转换自动完成
}

fn section_deref_noise() {
    println!("\n== 12. &*、&**、as_ref() 噪音 ==");
    let s = Rc::new(String::from("hello"));
    println!(
        "  bad={} {} good={}",
        bad_deref_noise(&s),
        bad_borrow_deref(&s),
        good_auto_deref(&s)
    );
    println!(
        "  什么时候 &* 是必须的: 目标类型不明确，例如泛型参数 `T: AsRef<str>` 或 `Box<dyn Error>` 的转换"
    );
}

// ===========================================================================
// 13. mut 滥用
// ===========================================================================

#[allow(unused_mut)] // rustc 的 unused_mut: 故意的反例
fn bad_mut() -> i32 {
    let mut a = 1;
    let mut b = 2;
    a + b
}

fn good_mut() -> i32 {
    let a = 1;
    let b = 2;
    a + b
}

fn section_mut() {
    println!("\n== 13. mut 滥用 ==");
    println!(
        "  bad={} good={} (rustc 自带 unused_mut 警告会帮你清理)",
        bad_mut(),
        good_mut()
    );
}

// ===========================================================================
// 14. static mut vs 原子
// ===========================================================================

// 反例: static mut。2024 edition 里对它取引用是硬错误 (static_mut_refs 默认 deny)，
// 直接读写也必须 unsafe，且多线程下是数据竞争 (UB)。这里只在单线程里演示"能跑"，千万别学。
static mut BAD_COUNTER: u32 = 0;

fn bad_static_mut() -> u32 {
    // SAFETY: 本演示只在单线程里调用。真实项目里不要这么做。
    unsafe {
        BAD_COUNTER += 1;
        BAD_COUNTER
    }
}

static GOOD_COUNTER: AtomicU32 = AtomicU32::new(0);

fn good_atomic() -> u32 {
    GOOD_COUNTER.fetch_add(1, Ordering::Relaxed) + 1
}

fn section_static_mut() {
    println!("\n== 14. static mut vs 原子类型 ==");
    println!("  bad  = {} {}", bad_static_mut(), bad_static_mut());
    println!(
        "  good = {} {} (无 unsafe，线程安全)",
        good_atomic(),
        good_atomic()
    );
    println!("  需要复杂全局状态时: static + Mutex / LazyLock / OnceLock，不要 static mut");
}

// ===========================================================================
// 15. panic 当控制流
// ===========================================================================

fn bad_panic_flow(v: &[i32]) -> Option<i32> {
    // 用 panic + catch_unwind 当 "return None": 昂贵 (展开栈)、依赖 panic=unwind、
    // 在 panic=abort 配置下直接崩溃，还会向 stderr 打印提示。
    std::panic::catch_unwind(|| {
        // 这里故意用 panic! 表示"没找到"
        #[allow(clippy::panic)] // restriction
        {
            if v.is_empty() {
                panic!("empty");
            }
        }
        v[0]
    })
    .ok()
}

fn good_option(v: &[i32]) -> Option<i32> {
    v.first().copied()
}

fn section_panic_flow() {
    println!("\n== 15. panic 当控制流 ==");
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {})); // 静音，免得 stderr 嘈杂
    let r = bad_panic_flow(&[]);
    std::panic::set_hook(hook);
    println!("  bad  = {r:?} (靠展开栈实现)");
    println!("  good = {:?} (普通返回值)", good_option(&[]));
}

// ===========================================================================
// 16. Arc<Mutex<_>> 崇拜
// ===========================================================================

#[allow(clippy::mutex_integer)] // restriction: 故意的反例
fn bad_mutex_int() -> u32 {
    let m = Mutex::new(0u32); // 单个整数: Atomic 更合适; 单线程时连锁都不需要
    *m.lock().unwrap() += 1;
    *m.lock().unwrap() // 2024 edition: 尾表达式里的临时守卫在局部变量之前释放
}

#[allow(clippy::arc_with_non_send_sync)] // suspicious (默认 warn): 故意的反例
fn bad_arc_refcell() -> usize {
    // Arc<RefCell<_>> 不是 Send/Sync，没法跨线程，Arc 白用; 该用 Rc<RefCell<_>> 甚至根本不共享
    let a = Arc::new(RefCell::new(vec![1, 2, 3]));
    a.borrow_mut().push(4);
    a.borrow().len()
}

fn good_plain() -> u32 {
    let mut n = 0u32;
    n += 1;
    n
}

fn section_arc_mutex() {
    println!("\n== 16. Arc<Mutex<_>> / Arc<RefCell<_>> 崇拜 ==");
    println!(
        "  bad_mutex_int = {} / bad_arc_refcell = {}",
        bad_mutex_int(),
        bad_arc_refcell()
    );
    println!(
        "  good_plain    = {} (需要跨线程才上 Arc<Mutex>; 单个计数器用 Atomic; 能消息传递就用 channel)",
        good_plain()
    );
}

// ===========================================================================
// 17. Box<dyn Any> 过度使用
// ===========================================================================

fn bad_any_bag() -> usize {
    let mut bag: HashMap<&str, Box<dyn Any>> = HashMap::new();
    bag.insert("port", Box::new(8080u16));
    bag.insert("name", Box::new(String::from("srv")));
    // 取值时要猜类型，猜错只得到 None (或 unwrap panic)
    let port = bag.get("port").and_then(|b| b.downcast_ref::<u32>()); // 写成 u32 了! 静默 None
    usize::from(port.is_some())
}

#[derive(Debug)]
enum Value {
    Port(u16),
    Name(String),
}

impl std::fmt::Display for Value {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Value::Port(p) => write!(f, "port:{p}"),
            Value::Name(n) => write!(f, "name:{n}"),
        }
    }
}

fn good_enum_bag() -> String {
    let bag: HashMap<&str, Value> = HashMap::from([
        ("port", Value::Port(8080)),
        ("name", Value::Name("srv".into())),
    ]);
    // 变体集合是封闭的，match 必须穷尽; 取错类型是编译期可见的
    match bag.get("port") {
        Some(Value::Port(p)) => format!("{p} / 另一项 = {}", bag["name"]),
        Some(other) => format!("意外的变体 {other}"),
        None => "missing".into(),
    }
}

fn section_any() {
    println!("\n== 17. Box<dyn Any> 当万能容器 ==");
    println!("  bad  : 把 u16 当 u32 取 => 命中数 {}", bad_any_bag());
    println!("  good : enum 建模 => {}", good_enum_bag());
}

// ===========================================================================
// 18. mem::forget
// ===========================================================================

struct Guard(&'static str);

impl Drop for Guard {
    fn drop(&mut self) {
        println!("    drop Guard({})", self.0);
    }
}

#[allow(clippy::mem_forget)] // restriction: 故意的反例
fn bad_forget() {
    let guard = Guard("forgotten");
    // 以为这样能"延长寿命/跳过清理"，其实泄漏了: 析构 (释放锁/关文件/回滚) 永远不会运行
    std::mem::forget(guard);
}

fn good_scope() {
    let _guard = Guard("scoped");
    // 离开作用域自动 drop
}

fn section_forget() {
    println!("\n== 18. mem::forget ==");
    println!("  bad_forget:");
    bad_forget();
    println!("  (上面没有任何 `drop Guard(forgotten)`)");
    println!("  good_scope:");
    good_scope();
    println!("  正当用途极少: FFI 把所有权交给 C (用 ManuallyDrop / Box::into_raw 表达得更清楚)");
}

// ===========================================================================
// 19. 大结构体按值传递 / 大 Err
// ===========================================================================

#[derive(Clone, Copy)]
struct Big {
    data: [u64; 64], // 512 字节
}

#[allow(clippy::large_types_passed_by_value)] // pedantic: 故意的反例
fn bad_big_by_value(b: Big) -> u64 {
    b.data.iter().sum()
}

fn good_big_by_ref(b: &Big) -> u64 {
    b.data.iter().sum()
}

fn section_big() {
    println!("\n== 19. 大结构体按值传递 ==");
    let b = Big { data: [1; 64] };
    println!("  size_of::<Big>() = {} 字节", std::mem::size_of::<Big>());
    println!("  good_big_by_ref = {}", good_big_by_ref(&b));
    println!(
        "  bad_big_by_value = {} (Copy 类型: 每次调用 memcpy 512 字节)",
        bad_big_by_value(b)
    );
}

// ===========================================================================
// 20. Vec<Vec<T>> 网格
// ===========================================================================

struct Grid<T> {
    w: usize,
    h: usize,
    cells: Vec<T>, // 一整块连续内存
}

impl<T: Clone> Grid<T> {
    fn new(w: usize, h: usize, fill: T) -> Self {
        Grid {
            w,
            h,
            cells: vec![fill; w * h],
        }
    }
    fn get(&self, x: usize, y: usize) -> Option<&T> {
        (x < self.w && y < self.h).then(|| &self.cells[y * self.w + x])
    }
    fn set(&mut self, x: usize, y: usize, v: T) {
        assert!(x < self.w && y < self.h, "out of bounds");
        self.cells[y * self.w + x] = v;
    }
    fn row(&self, y: usize) -> &[T] {
        &self.cells[y * self.w..(y + 1) * self.w]
    }
}

fn section_grid() {
    println!("\n== 20. Vec<Vec<T>> 网格 vs 扁平 Vec ==");
    let nested = vec![vec![0u8; 3]; 2]; // 3 次分配: 外层 1 + 每行 1 (2 行 => 共 3 个堆块)
    println!(
        "  Vec<Vec<u8>>: {} 行，每行独立堆分配，行可以长短不一 (非法状态可表示)",
        nested.len()
    );
    let mut g = Grid::new(3, 2, 0u8);
    g.set(1, 1, 7);
    println!(
        "  扁平 Grid: 一块内存; get(1,1)={:?} get(9,9)={:?} row(1)={:?}",
        g.get(1, 1),
        g.get(9, 9),
        g.row(1)
    );
}

// ===========================================================================
// 21. 过度生命周期 / 'static
// ===========================================================================

#[allow(clippy::needless_lifetimes)] // 故意的反例: 省略规则已经覆盖
fn bad_lifetime<'a>(s: &'a str) -> &'a str {
    s.trim()
}

fn good_elided(s: &str) -> &str {
    s.trim()
}

#[allow(clippy::redundant_static_lifetimes)] // 故意的反例
const BAD_NAME: &'static str = "lab";
const GOOD_NAME: &str = "lab";

// 更隐蔽的: 参数要求 &'static str，调用者只能传字面量/泄漏的字符串
fn bad_static_param(s: &'static str) -> usize {
    s.len()
}

fn good_borrowed_param(s: &str) -> usize {
    s.len()
}

fn section_lifetimes() {
    println!("\n== 21. 多余的生命周期标注 / 'static ==");
    println!(
        "  bad={:?} good={:?}",
        bad_lifetime("  x "),
        good_elided("  x ")
    );
    println!("  const: {BAD_NAME} {GOOD_NAME}");
    let runtime = String::from("built at runtime");
    println!(
        "  good_borrowed_param(&runtime) = {}",
        good_borrowed_param(&runtime)
    );
    println!(
        "  bad_static_param 只收字面量: {} (传 &runtime 会 E0597/E0521)",
        bad_static_param("literal")
    );
}

fn main() {
    section_clone();
    section_stringly();
    section_bools();
    section_index_loop();
    section_ptr_arg();
    section_unwrap();
    section_rc_refcell();
    section_boxes();
    section_style();
    section_iterators();
    section_strings();
    section_deref_noise();
    section_mut();
    section_static_mut();
    section_panic_flow();
    section_arc_mutex();
    section_any();
    section_forget();
    section_big();
    section_grid();
    section_lifetimes();
}
