//! # c17_state_machine：`async fn` 在编译器眼里就是一个枚举状态机
//!
//! 运行：`cargo run -p lab --bin c17_state_machine`
//!
//! 观察：
//! - [1] 先用 `async fn compute` 写一段有两个 `.await` 的逻辑，用带编号的 `poll` 日志驱动它，
//!   会看到它被 poll 了 4 次（3 次 `Pending` + 1 次 `Ready`）：每次 `Pending` 都对应“在某个 await 处暂停”。
//!   注意 `poll #n` 那行是 poll 返回之后才打印的，所以函数体内部的打印会出现在它的上面。
//! - [2] 再手写一个 `enum Compute { Start, Awaiting1, Awaiting2, Done }` 并 `impl Future`，
//!   这就是编译器大致会为你生成的东西（真实的生成物更复杂，但骨架一样）。
//!   每次状态切换都会打印 `状态: A -> B`；两种写法输出的结果与 poll 次数完全一致。
//! - [3] 比较两者 `size_of_val`：都是“最大那个状态需要的字段 + 判别式（discriminant）”。
//! - [4] 跨 `.await` 持有借用的 `async fn` 能正常工作，但它生成的类型是“自引用”的，
//!   所以不是 `Unpin`；手写状态机因为只存“拥有的值”所以是 `Unpin`。用小探针打印出来。
//!
//! ## 试着改改
//! 1. 在 `compute`（async 版）里再加一个 `Countdown::new(1).await;`，
//!    观察 poll 次数增加；然后尝试在手写版里也补一个 `Awaiting3` 状态，体会“await 越多状态越多”。
//! 2. 把手写版 `Awaiting1` 的 `local` 字段连同构造、解构处一起删掉，只留下 `local2 = local + 1`：
//!    编译错误 E0425（找不到 `local`）——这正是“跨 await 还要用的局部变量必须放进状态”的原因。
//! 3. 取消注释 `_demo_error` 函数（里面是 `assert_unpin(&borrowing_across_await())`）：
//!    编译错误 E0277（async fn 生成的 future 不是 `Unpin`，因为它内部可能含自引用）。
//! 4. 在手写版的 `Done` 分支之后再 poll 一次（在 `drive` 里多调一次）：panic，
//!    这是 Future 的约定：返回 `Ready` 之后不要再 poll。
//! 5. 把 `Countdown::new(2)` 改成 `Countdown::new(0)`：第一次 poll 就能越过第一个 await，
//!    观察总 poll 次数变化——await 一个“已经就绪”的 future 不会让出线程。

use std::marker::PhantomData;
use std::mem::{replace, size_of_val};
use std::pin::{Pin, pin};
use std::task::{Context, Poll, Waker};

// ---------------------------------------------------------------------------
// 积木：Countdown —— 前 n 次 poll 返回 Pending，之后 Ready
// ---------------------------------------------------------------------------

/// 一个“还要等 n 轮”的 future。
///
/// 每次返回 `Pending` 前先 `wake_by_ref()`，表示“请马上再 poll 我”。
/// 它不含任何自引用，所以自动 `Unpin`。
struct Countdown {
    left: u32,
}

impl Countdown {
    fn new(n: u32) -> Self {
        Countdown { left: n }
    }
}

impl Future for Countdown {
    type Output = ();

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        if self.left == 0 {
            Poll::Ready(())
        } else {
            self.left -= 1;
            cx.waker().wake_by_ref();
            Poll::Pending
        }
    }
}

/// 带日志的驱动：每次 poll 都打印结果，返回 (输出, poll 次数)。
fn drive<F: Future>(fut: F) -> (F::Output, u32) {
    let mut fut = pin!(fut);
    let mut cx = Context::from_waker(Waker::noop());
    let mut polls = 0;
    loop {
        polls += 1;
        match fut.as_mut().poll(&mut cx) {
            Poll::Pending => println!("    poll #{polls} -> Pending"),
            Poll::Ready(v) => {
                println!("    poll #{polls} -> Ready");
                return (v, polls);
            }
        }
    }
}

// ---------------------------------------------------------------------------
// [1] 用 async fn 写的版本
// ---------------------------------------------------------------------------

/// 两个 await，三个局部变量里有两个要“活过” await：`a`（参数）、`local`、`local2`。
///
/// 编译器要把这些跨 await 存活的变量都放进 future 里——这就是 future 的“状态”。
async fn compute(a: u32) -> u32 {
    println!("    [async] 进入函数体，a = {a}");
    let local = a * 10;
    Countdown::new(2).await; // 第一个暂停点
    let local2 = local + 1;
    println!("    [async] 第一个 await 之后，local2 = {local2}");
    Countdown::new(1).await; // 第二个暂停点
    println!("    [async] 第二个 await 之后，返回 local2 + a");
    local2 + a
}

// ---------------------------------------------------------------------------
// [2] 手写的等价状态机
// ---------------------------------------------------------------------------

/// 大致就是编译器会生成的类型。
///
/// 关键点：**每个 `.await` 对应一个状态**，状态里存着“从这个暂停点恢复时还需要的一切”：
/// - 跨 await 还要用的局部变量（`a`、`local`、`local2`）；
/// - 当前正在等待的子 future（`fut`）。
/// - 没有跨 await 的临时值不需要存（比如 `Start` 里只有参数 `a`）。
enum Compute {
    /// 还没被 poll 过：只存着参数。
    Start { a: u32 },
    /// 在第一个 `.await` 处暂停。
    Awaiting1 { a: u32, local: u32, fut: Countdown },
    /// 在第二个 `.await` 处暂停。
    Awaiting2 { a: u32, local2: u32, fut: Countdown },
    /// 已经返回过结果。
    Done,
}

impl Compute {
    fn new(a: u32) -> Self {
        Compute::Start { a }
    }

    fn name(&self) -> &'static str {
        match self {
            Compute::Start { .. } => "Start",
            Compute::Awaiting1 { .. } => "Awaiting1",
            Compute::Awaiting2 { .. } => "Awaiting2",
            Compute::Done => "Done",
        }
    }
}

impl Future for Compute {
    type Output = u32;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<u32> {
        // `Compute` 的所有字段都是 Unpin（u32、Countdown），所以它自己也是 Unpin，
        // 我们可以放心地用 `get_mut` 把 `Pin<&mut Self>` 拆成 `&mut Self`。
        // 编译器生成的状态机若含自引用就做不到这一点——这是 Pin 存在的原因。
        let this = self.get_mut();

        // 循环：一次 poll 里可以连续经过多个状态，直到某个子 future 返回 Pending 才让出。
        loop {
            match this {
                Compute::Start { a } => {
                    let a = *a;
                    println!("    [手写] 进入函数体，a = {a}");
                    let local = a * 10;
                    println!("    状态: Start -> Awaiting1");
                    *this = Compute::Awaiting1 {
                        a,
                        local,
                        fut: Countdown::new(2),
                    };
                }
                Compute::Awaiting1 { a, local, fut } => {
                    // 子 future 住在我们的状态里；Countdown 是 Unpin，用 Pin::new 即可。
                    match Pin::new(fut).poll(cx) {
                        Poll::Pending => return Poll::Pending, // 状态不变，下次从这里继续
                        Poll::Ready(()) => {
                            let (a, local) = (*a, *local);
                            let local2 = local + 1;
                            println!("    [手写] 第一个 await 之后，local2 = {local2}");
                            println!("    状态: Awaiting1 -> Awaiting2");
                            *this = Compute::Awaiting2 {
                                a,
                                local2,
                                fut: Countdown::new(1),
                            };
                        }
                    }
                }
                Compute::Awaiting2 { a, local2, fut } => match Pin::new(fut).poll(cx) {
                    Poll::Pending => return Poll::Pending,
                    Poll::Ready(()) => {
                        let result = *local2 + *a;
                        println!("    [手写] 第二个 await 之后，返回 local2 + a");
                        println!("    状态: Awaiting2 -> Done");
                        // 换成 Done，防止重复使用；`replace` 也能用来把旧状态“搬出来”。
                        let old = replace(this, Compute::Done);
                        debug_assert_eq!(old.name(), "Awaiting2");
                        return Poll::Ready(result);
                    }
                },
                Compute::Done => panic!("`Compute` 在返回 Ready 之后又被 poll 了"),
            }
        }
    }
}

// ---------------------------------------------------------------------------
// [4] Unpin 探针 + 跨 await 持有借用的 async fn
// ---------------------------------------------------------------------------

/// 编译期要求 `T: Unpin`；取消注释调用处就会看到 E0277。
#[allow(dead_code)]
fn assert_unpin<T: Unpin>(_: &T) {}

/// 在 await 之后还要用 `r`，而 `r` 借用的是 `data`——它俩都是局部变量，都得存进 future。
///
/// 于是 future 内部出现：`r` 是一个指向 **future 自己内部** `data` 字段的引用。
/// 这就是“自引用结构（self-referential struct）”。
/// 如果这个 future 在两次 poll 之间被移动（比如从栈搬到堆），`data` 搬走了，
/// `r` 却还指着旧地址 => 悬垂引用。
/// 所以：编译器把这类 future 标记为 `!Unpin`，要求在第一次 poll 之前先 Pin 住（pin!/Box::pin），
/// 之后就保证它再也不会被移动。
async fn borrowing_across_await() -> usize {
    let data = [1u8, 2, 3];
    let r = &data; // 借用自己的局部变量
    Countdown::new(1).await;
    r.len() // await 之后继续用借用
}

// 取消注释即可看到（实测 rustc 1.97.1）：
//   error[E0277]: `{async fn body of borrowing_across_await()}` cannot be unpinned
// fn _demo_error() {
//     assert_unpin(&borrowing_across_await());
// }

/// 运行期“Unpin 探针”：利用方法解析优先级（自动引用特化）在运行时回答“T 是不是 Unpin”。
/// 原理：`Probe<T>` 只有在 `T: Unpin` 时才有按值匹配的 `ViaUnpin::check`，
/// 否则退回到需要多一层自动引用的 `ViaAny::check`。优先级更高的那个先被选中。
struct Probe<T>(PhantomData<T>);

trait ViaAny {
    fn check(&self) -> bool {
        false
    }
}
impl<T> ViaAny for &Probe<T> {}

trait ViaUnpin {
    fn check(&self) -> bool {
        true
    }
}
impl<T: Unpin> ViaUnpin for Probe<T> {}

/// 推断出表达式的类型 T，再询问 T 是否 Unpin。
fn probe<T>(_: &T) -> Probe<T> {
    Probe(PhantomData)
}

macro_rules! is_unpin {
    ($e:expr) => {{ (&probe(&$e)).check() }};
}

fn main() {
    println!("===== c17_state_machine =====\n");

    // -----------------------------------------------------------------------
    println!("[1] async fn 版本：用日志驱动，数一数 poll 了几次");
    let (r1, polls1) = drive(compute(4));
    println!("    结果 = {r1}，共 poll {polls1} 次\n");
    // 为什么是 4 次：Countdown(2) 会 Pending 2 次，Countdown(1) 会 Pending 1 次，共 3 次 Pending，
    // 最后一次 poll 才 Ready，所以是 3 + 1 = 4 次。
    //   poll #1：进入函数体 -> 第一个 await -> Pending
    //   poll #2：Countdown(2) 第二次 Pending
    //   poll #3：第一个 await 完成 -> 第二个 await -> Pending
    //   poll #4：第二个 await 完成，函数返回 -> Ready

    // -----------------------------------------------------------------------
    println!("[2] 手写状态机版本：状态切换逐步打印");
    let (r2, polls2) = drive(Compute::new(4));
    println!("    结果 = {r2}，共 poll {polls2} 次");
    assert_eq!((r1, polls1), (r2, polls2), "两种写法应当等价");
    println!("    两种写法的结果与 poll 次数完全一致\n");

    // -----------------------------------------------------------------------
    println!("[3] 大小对比（取决于编译器版本，只看量级）");
    let fut_async = compute(4);
    let fut_manual = Compute::new(4);
    println!(
        "    size_of_val(async 版)  = {} 字节",
        size_of_val(&fut_async)
    );
    println!(
        "    size_of_val(手写状态机) = {} 字节",
        size_of_val(&fut_manual)
    );
    println!("    -> 都约等于“最大状态的字段之和 + 判别式”，不会因为 await 的个数线性增长。");
    println!("       编译器还会做“字段重叠”优化：互斥的状态共用同一块内存。\n");

    // -----------------------------------------------------------------------
    println!("[4] 自引用 => !Unpin");
    println!(
        "    手写状态机 Compute 是 Unpin?           {}",
        is_unpin!(fut_manual)
    );
    println!(
        "    Countdown 是 Unpin?                    {}",
        is_unpin!(Countdown::new(0))
    );
    println!(
        "    async fn compute(..) 的 future 是 Unpin? {}",
        is_unpin!(fut_async)
    );
    let borrowing = borrowing_across_await();
    println!(
        "    borrowing_across_await() 的 future 是 Unpin? {}",
        is_unpin!(borrowing)
    );
    println!("    （编译器对 async 块一律保守地标成 !Unpin，不管内部有没有真的自引用；）");
    println!("    （这样日后改函数体、加了借用，也不会破坏下游代码的“可移动”假设。）");
    let (len, polls) = drive(borrowing);
    println!(
        "    它照样能正常运行：len = {len}，poll {polls} 次（因为 drive 内部用 pin! 钉住了它）"
    );

    println!("\n===== 完 =====");
}
