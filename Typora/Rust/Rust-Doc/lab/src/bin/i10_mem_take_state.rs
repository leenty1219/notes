//! # i10_mem_take_state：`mem::take/replace/swap`、`Option::take`、状态机转换，以及一堆小而美的语法
//!
//! 运行：`cargo run -p lab --bin i10_mem_take_state`
//!
//! 观察输出：
//! - 第 1 节：`&mut self` 方法里想把字段"按值"拿走再放回新值：`mem::replace` / `mem::take` / `Option::take`；
//! - 第 2 节：用枚举做状态机，`step(&mut self)` 里用 `mem::replace` 做状态转换；
//! - 第 3 节：`Option::take` / `replace` / `get_or_insert_with` 实现链表头插、懒初始化；
//! - 第 4 节：`iter::from_fn` / `successors` / `repeat_with` / `once` / `empty`；
//! - 第 5 节：`let else`、`matches!`、`if let` 链（let chains，edition 2024 稳定）；
//! - 第 6 节：`Option` 组合子：`map / and_then / ok_or / filter / zip / unwrap_or_else`；
//! - 第 7 节：`const fn`、`const` vs `static`、`debug_assert!`。
//!
//! ## 试着改改
//! 1. 第 1 节把 `mem::take(&mut self.buf)` 换成 `self.buf`（想直接 move 出字段）
//!    → 编译错误 E0507（cannot move out of `self.buf` which is behind a mutable reference）。
//! 2. 第 5 节 `let Some(n) = parse(..) else { println!(..); };`（else 块里不 return/continue/panic）
//!    → 编译错误 E0308（`else` clause of `let...else` does not diverge）。
//! 3. 第 5 节的 let chain（`if let ... && let ... && ...`）：把这个文件复制出来用 `rustc --edition 2021` 编译
//!    → 编译错误（let chains are only allowed in Rust 2024 or later）。
//! 4. 第 7 节：把 `const fn square` 的 `const` 去掉
//!    → 编译错误 E0015（cannot call non-const function in constants）。
//! 5. 第 7 节：在 `main` 末尾加 `let big = [0u8; square(3)];`（不加 `as usize`）
//!    → 编译错误 E0308（mismatched types：数组长度必须是 usize）。

use std::iter;
use std::mem;

// ============ 1. mem::take / replace / swap ============
#[derive(Debug, Default)]
struct Logger {
    buf: Vec<String>,
    name: String,
}

impl Logger {
    // 把缓冲区"交出去"，自己留一个空的：典型的 flush
    fn flush(&mut self) -> Vec<String> {
        mem::take(&mut self.buf) // 等价于 mem::replace(&mut self.buf, Vec::new())
    }

    fn rename(&mut self, new_name: &str) -> String {
        // replace：放入指定的新值，返回旧值
        mem::replace(&mut self.name, new_name.to_string())
    }
}

// ============ 2. 状态机 ============
#[derive(Debug)]
enum Job {
    Idle,
    Running { name: String, ticks: u32 },
    Done(String),
}

impl Job {
    // &mut self 想"消耗"旧状态得到新状态：先用 replace 把 self 换成占位的 Idle，
    // 再对拿到手的旧状态按值 match
    fn step(&mut self) {
        *self = match mem::replace(self, Job::Idle) {
            Job::Idle => Job::Running {
                name: "任务甲".to_string(),
                ticks: 0,
            },
            Job::Running { name, ticks } if ticks >= 2 => Job::Done(name), // name 按值 move 走了
            Job::Running { name, ticks } => Job::Running {
                name,
                ticks: ticks + 1,
            },
            Job::Done(n) => Job::Done(n),
        };
    }
}

// ============ 3. 链表：Option<Box<Node>> + take ============
#[derive(Debug)]
struct Node {
    val: i32,
    next: Option<Box<Node>>,
}

#[derive(Debug, Default)]
struct Stack {
    head: Option<Box<Node>>,
}

impl Stack {
    fn push(&mut self, val: i32) {
        // take：把 head 取出（原位置变 None），作为新节点的 next
        let node = Box::new(Node {
            val,
            next: self.head.take(),
        });
        self.head = Some(node);
    }
    fn pop(&mut self) -> Option<i32> {
        self.head.take().map(|node| {
            self.head = node.next; // 把下一个节点接成新的 head
            node.val
        })
    }
}

// ============ 5. let else / matches! ============
fn parse_pair(s: &str) -> Option<(i32, i32)> {
    let Some((a, b)) = s.split_once(',') else {
        return None; // else 块必须发散：return / break / continue / panic
    };
    let (Ok(a), Ok(b)) = (a.trim().parse(), b.trim().parse()) else {
        return None;
    };
    Some((a, b))
}

// 给 unwrap_or_else 演示"惰性求值"：只有真的缺值才会被调用
fn fallback() -> i32 {
    println!("  （fallback 被调用）");
    40 + 2
}

// ============ 7. const fn / const / static ============
const fn square(x: u32) -> u32 {
    x * x
}
const SQUARE: u32 = square(12); // 编译期求值
static GREETING: &str = "你好"; // 'static 生命周期，有固定地址
const LIMITS: [u32; 3] = [1, square(2), square(3)];

fn main() {
    println!("== 1. take / replace / swap ==");
    let mut lg = Logger {
        buf: vec!["a".into(), "b".into()],
        name: "old".into(),
    };
    let flushed = lg.flush();
    println!("flush → {flushed:?}，logger.buf 现在是 {:?}", lg.buf);
    let old = lg.rename("new");
    println!("rename 返回旧名 {old:?}，现在 {:?}", lg.name);
    let mut x = 1;
    let mut y = 2;
    mem::swap(&mut x, &mut y);
    println!("swap 后 x={x} y={y}");
    let mut v1 = vec![1];
    let mut v2 = vec![2, 3];
    mem::swap(&mut v1, &mut v2); // 交换的只是 (ptr, len, cap) 三元组，不拷贝元素
    println!("swap Vec 后 v1={v1:?} v2={v2:?}");

    println!("\n== 2. 状态机 ==");
    let mut job = Job::Idle;
    for i in 0..6 {
        println!("第 {i} 步前：{job:?}");
        job.step();
    }
    println!("最终：{job:?}");

    println!("\n== 3. Option::take / replace / get_or_insert_with ==");
    let mut st = Stack::default();
    for n in [1, 2, 3] {
        st.push(n);
    }
    print!("pop 顺序：");
    while let Some(n) = st.pop() {
        print!("{n} ");
    }
    println!();
    let mut slot: Option<i32> = Some(5);
    println!("take()={:?} 之后 slot={slot:?}", slot.take());
    println!("replace(9)={:?} 之后 slot={slot:?}", slot.replace(9));
    let mut cache: Option<String> = None;
    let s = cache.get_or_insert_with(|| {
        println!("  （第一次才会算）");
        "expensive".to_string()
    });
    s.push('!');
    println!("get_or_insert_with → {cache:?}");
    let _ = cache.get_or_insert_with(|| unreachable!("已经有值，不会再调用闭包"));

    println!("\n== 4. 迭代器构造函数 ==");
    // from_fn：用闭包状态机造迭代器，返回 None 结束
    let mut state = (0u32, 1u32);
    let fib: Vec<u32> = iter::from_fn(|| {
        let r = state.0;
        state = (state.1, state.0 + state.1);
        Some(r)
    })
    .take(10)
    .collect();
    println!("from_fn 斐波那契：{fib:?}");
    // successors：下一个值由上一个值算出，None 结束
    let pow2: Vec<u32> = iter::successors(Some(1u32), |&n| n.checked_mul(2))
        .take(8)
        .collect();
    println!("successors 2 的幂：{pow2:?}");
    let collatz: Vec<u64> = iter::successors(Some(6u64), |&n| match n {
        1 => None,
        n if n % 2 == 0 => Some(n / 2),
        n => Some(3 * n + 1),
    })
    .collect();
    println!("successors Collatz(6)：{collatz:?}");
    let mut counter = 0;
    let rep: Vec<i32> = iter::repeat_with(|| {
        counter += 10;
        counter
    })
    .take(3)
    .collect();
    println!("repeat_with：{rep:?}");
    let chained: Vec<i32> = iter::once(0).chain([1, 2]).chain(iter::empty()).collect();
    println!("once + chain + empty：{chained:?}");
    println!(
        "repeat_n(\"ab\", 3).collect::<String>() = {}",
        iter::repeat_n("ab", 3).collect::<String>() // repeat_n：Rust 1.82 稳定，比 repeat().take() 更精确
    );

    println!("\n== 5. let else / matches! / let chains ==");
    for s in ["3, 4", "3;4", "x,4"] {
        let Some((a, b)) = parse_pair(s) else {
            println!("{s:?} 解析失败，跳过");
            continue;
        };
        println!("{s:?} → a+b={}", a + b);
    }
    let c = 'k';
    println!(
        "matches!(c, 'a' | 'e' | 'i' | 'o' | 'u') = {}",
        matches!(c, 'a' | 'e' | 'i' | 'o' | 'u')
    );
    let n = Some(7);
    println!(
        "matches!(n, Some(x) if x > 5) = {}",
        matches!(n, Some(x) if x > 5)
    );
    // let chains：edition 2024 + Rust 1.88 起稳定
    let input = Some("42");
    if let Some(s) = input
        && let Ok(num) = s.parse::<i32>()
        && num > 40
    {
        println!("let chain：解析出 {num}，大于 40");
    }

    println!("\n== 6. Option 组合子 ==");
    let name: Option<&str> = Some("  rust  ");
    println!("map(trim)               = {:?}", name.map(str::trim));
    println!(
        "and_then(parse)         = {:?}",
        Some("42").and_then(|s| s.parse::<i32>().ok())
    );
    println!(
        "filter(>5)              = {:?} {:?}",
        Some(3).filter(|&x| x > 5),
        Some(8).filter(|&x| x > 5)
    );
    println!(
        "ok_or                   = {:?}",
        None::<i32>.ok_or("没有值")
    );
    println!(
        "zip                     = {:?} {:?}",
        Some(1).zip(Some('a')),
        Some(1).zip(None::<char>)
    );
    let missing: Option<i32> = "x".parse().ok();
    println!(
        "unwrap_or_else          = {}",
        missing.unwrap_or_else(fallback) // 只有 None 时才调用 fallback，所以输出里会有"fallback 被调用"
    );
    println!("map_or                  = {}", Some(3).map_or(0, |x| x * 2));
    println!(
        "or / xor                = {:?} {:?}",
        None.or(Some(1)),
        Some(1).xor(Some(2))
    );
    println!(
        "is_some_and             = {}",
        Some(5).is_some_and(|x| x > 3)
    );

    println!("\n== 7. const fn / const / static / debug_assert ==");
    println!("SQUARE={SQUARE} LIMITS={LIMITS:?} GREETING={GREETING}");
    let arr = [0u8; square(3) as usize]; // const fn 的结果可以当数组长度
    println!("数组长度 = {}", arr.len());
    debug_assert!(arr.len() == 9, "debug 构建才检查，release 会被删掉");
    assert_eq!(SQUARE, 144);
}
