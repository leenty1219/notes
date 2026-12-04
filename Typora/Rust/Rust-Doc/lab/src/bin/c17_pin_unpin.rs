//! # c17_pin_unpin：`Pin`、`Unpin`、`PhantomPinned`、`pin!`、`Box::pin` 一次讲清
//!
//! 运行：`cargo run -p lab --bin c17_pin_unpin`
//!
//! 核心问题：有些值一旦开始使用就 **不能再被移动**（move）。
//! 典型例子：自引用结构（内部有指向自己某个字段的指针），以及 `async` 块生成的状态机
//! （借用跨 `.await` 时会指向自己的局部变量）。`Pin<P>` 是“承诺这个值不会再被移动”的指针包装。
//!
//! 观察（输出里的 `[1]`…`[7]`）：
//! - [1] `Unpin` 是自动实现的标记 trait（auto trait）：绝大多数类型都是 `Unpin`（“移动无所谓”），
//!   含 `PhantomPinned` 的类型和 async 块不是。用探针直接打印 true/false。
//! - [2] 对 `Unpin` 类型，`Pin` 形同虚设：`Pin::new` / `get_mut` / `DerefMut` 全可用。
//! - [3] 对 `!Unpin` 类型：`Box::pin` / `pin!` 是造 `Pin` 的两条安全路径；
//!   堆上的值地址稳定，`Pin<Box<T>>` 本身可以随便搬（搬的只是指针）。
//! - [4] 自引用结构：**不用 Pin** 时 `mem::swap` 会让内部指针指向错误的位置（打印可见），
//!   **用 Pin + PhantomPinned** 后同样的操作无法通过编译（E0596），指针永远有效。
//! - [5] `Vec<Pin<Box<dyn Future<Output = ()>>>>`：把不同类型的 future 放进同一个容器并手动轮询，
//!   这就是 `join_all` / 执行器任务队列做的事。
//! - [6] 手写“结构化 pin 投影”：泛型包装器 `Counted<F>` 如何安全地 poll 内部 `!Unpin` 的 `F`
//!   （`pin-project` 宏自动帮你生成的就是这段 unsafe）。
//! - [7] `Pin<&mut T>` / `Pin<Box<T>>` 的 API 速查。
//!
//! ## 试着改改
//! 1. 取消注释 [3] 里的 `Pin::new(&mut unmovable)`：编译错误 E0277（`PhantomPinned` cannot be unpinned）。
//! 2. 取消注释 [4] 里的 `mem::swap(&mut *p1, &mut *p2)`：编译错误 E0596
//!    （cannot borrow data in dereference of `Pin<Box<SelfRef>>` as mutable，`DerefMut` 没有实现）。
//! 3. 删掉 `SelfRef` 里的 `_pin: PhantomPinned` 字段：结构体变回 `Unpin`，
//!    `get_unchecked_mut` 的 unsafe 契约不再有“编译器保护”，上面 [4] 的 swap 注释也就能编译了
//!    （同时说明：`PhantomPinned` 是“我是自引用的”声明）。
//! 4. 把 [5] 里某个 future 的 `YieldN(3)` 改成 `YieldN(10)`，观察轮询轮数变化与完成顺序。
//! 5. 在 [6] 的 `Counted::poll` 开头加一行 `let _this = self.as_mut().get_mut();`：
//!    编译错误 E0277（`F` cannot be unpinned：`F` 不一定 Unpin，get_mut 不可用）——投影必须 unsafe 或借助 `pin-project`。

use std::marker::{PhantomData, PhantomPinned};
use std::mem::{size_of, swap};
use std::pin::{Pin, pin};
use std::ptr;
use std::task::{Context, Poll, Waker};

// ---------------------------------------------------------------------------
// 运行期 Unpin 探针（自动引用特化技巧：原理见 c17_state_machine 的同名代码）
// ---------------------------------------------------------------------------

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

fn probe<T>(_: &T) -> Probe<T> {
    Probe(PhantomData)
}

macro_rules! is_unpin {
    ($e:expr) => {{ (&probe(&$e)).check() }};
}

// ---------------------------------------------------------------------------
// 积木
// ---------------------------------------------------------------------------

/// 一个含 `PhantomPinned` 的类型：零大小的“我不想被移动”标记，让整个结构体变成 `!Unpin`。
struct Unmovable {
    name: &'static str,
    _pin: PhantomPinned,
}

/// 前 n 次 poll 返回 Pending（并立刻自我唤醒），之后 Ready。自身是 Unpin。
struct YieldN(u32);

impl Future for YieldN {
    type Output = ();
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        if self.0 == 0 {
            Poll::Ready(())
        } else {
            self.0 -= 1;
            cx.waker().wake_by_ref();
            Poll::Pending
        }
    }
}

// ---------------------------------------------------------------------------
// [4] 自引用结构：没有 Pin 保护的版本 vs 有 Pin 保护的版本
// ---------------------------------------------------------------------------

/// **反面教材**：自引用但没有 `PhantomPinned`，所以是 `Unpin`，编译器不会阻止你移动它。
struct Naive {
    data: String,
    /// 指向自己的 `data` 字段（裸指针；用引用的话生命周期没法表达“指向自己”）。
    ptr: *const String,
}

impl Naive {
    /// 必须“先放好位置，再初始化指针”：如果在构造函数里取地址再返回，
    /// 返回时结构体已经被移动了，指针立刻悬垂。
    fn new_uninit(s: &str) -> Self {
        Naive {
            data: s.to_string(),
            ptr: ptr::null(),
        }
    }

    fn init(&mut self) {
        self.ptr = &self.data;
    }

    fn via_ptr(&self) -> &str {
        // SAFETY: 演示用。ptr 指向某个仍然有效的 String（swap 之后指向的是“另一个变量”的 data，
        // 内存依旧合法，只是内容不是我们以为的那个）。所以这里不会产生未定义行为，
        // 只会得到“错误的值”——而在真实场景（比如值被移出作用域）则会是悬垂指针。
        unsafe { &*self.ptr }
    }
}

/// **正确做法**：加 `PhantomPinned`，并且只提供 `Pin<Box<Self>>` 形式的构造器。
struct SelfRef {
    data: String,
    ptr: *const String,
    _pin: PhantomPinned,
}

impl SelfRef {
    fn new(s: &str) -> Pin<Box<Self>> {
        // 1) 先把结构体放到堆上并 Pin 住：从此它的地址固定。
        let mut boxed = Box::pin(SelfRef {
            data: s.to_string(),
            ptr: ptr::null(),
            _pin: PhantomPinned,
        });
        // 2) 地址已经固定，现在取自己字段的地址是安全的。
        let p: *const String = &boxed.data;
        // SAFETY: 我们只改写 `ptr` 这一个字段，没有把整个 SelfRef 移走。
        unsafe {
            boxed.as_mut().get_unchecked_mut().ptr = p;
        }
        boxed
    }

    fn data(self: Pin<&Self>) -> &str {
        &self.get_ref().data
    }

    fn via_ptr(self: Pin<&Self>) -> &str {
        // SAFETY: `ptr` 在 `new` 里被设置为指向本结构体内部的 `data`；
        // 结构体是 `!Unpin` 且被 Pin 住，保证自此再也不会被移动，因此这个指针一直有效。
        unsafe { &*self.ptr }
    }
}

// ---------------------------------------------------------------------------
// [6] 手写 pin 投影：给任意 Future 包一层“数 poll 次数”的壳
// ---------------------------------------------------------------------------

struct Counted<F> {
    inner: F,
    polls: u32,
}

impl<F: Future> Future for Counted<F> {
    type Output = (F::Output, u32);

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        // 普通字段 `polls`：不需要 pin，直接通过 Pin<&mut Self> 的 DerefMut 吗？——不行！
        // 因为 `F` 可能 !Unpin，整个 `Counted<F>` 也就可能 !Unpin，DerefMut 不可用。
        // 所以连“改计数器”也要走 `get_unchecked_mut`。
        //
        // SAFETY: 只修改 `polls`，不移动任何字段。
        unsafe {
            self.as_mut().get_unchecked_mut().polls += 1;
        }

        // “结构化 pin 投影”：从 Pin<&mut Counted<F>> 得到 Pin<&mut F>。
        // SAFETY 需要同时满足：
        //   a) 我们从不把 `inner` 移出 `Counted`（上面、下面都没有）；
        //   b) `Counted` 没有手写的 `Drop` 去移动 `inner`；
        //   c) 只有当 F: Unpin 时 `Counted<F>` 才是 Unpin（自动 trait 就是这么推导的，符合要求）。
        let inner = unsafe { self.as_mut().map_unchecked_mut(|s| &mut s.inner) };
        match inner.poll(cx) {
            Poll::Ready(v) => Poll::Ready((v, self.polls)),
            Poll::Pending => Poll::Pending,
        }
    }
}

/// 手动把一个 future 驱动到完成（空 Waker + 忙等，足够演示）。
fn block_on<F: Future>(fut: F) -> F::Output {
    let mut fut = pin!(fut);
    let mut cx = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(v) = fut.as_mut().poll(&mut cx) {
            return v;
        }
    }
}

fn main() {
    println!("===== c17_pin_unpin =====\n");

    // -----------------------------------------------------------------------
    println!("[1] Unpin 是 auto trait：谁是 Unpin？");
    println!(
        "    i32                          Unpin = {}",
        is_unpin!(1i32)
    );
    println!(
        "    String                       Unpin = {}",
        is_unpin!(String::new())
    );
    println!(
        "    Vec<u8>                      Unpin = {}",
        is_unpin!(Vec::<u8>::new())
    );
    println!(
        "    &mut i32                     Unpin = {}",
        is_unpin!(&mut 1i32)
    );
    println!(
        "    PhantomPinned                Unpin = {}",
        is_unpin!(PhantomPinned)
    );
    println!(
        "    Unmovable（含 PhantomPinned） Unpin = {}",
        is_unpin!(Unmovable {
            name: "u",
            _pin: PhantomPinned
        })
    );
    println!(
        "    async {{ }} 块                 Unpin = {}",
        is_unpin!(async {})
    );
    println!(
        "    Pin<Box<async 块>>           Unpin = {}",
        is_unpin!(Box::pin(async {}))
    );
    println!(
        "    YieldN（手写 future）        Unpin = {}",
        is_unpin!(YieldN(0))
    );
    println!(
        "    -> 规则：所有字段都是 Unpin，则整个类型自动 Unpin；`Pin<Box<T>>` 永远 Unpin（它只是个指针）。\n"
    );

    // -----------------------------------------------------------------------
    println!("[2] 对 Unpin 类型，Pin 几乎没有约束");
    let mut x = 10;
    let mut pinned = Pin::new(&mut x); // 需要 i32: Unpin；安全
    *pinned += 1; // DerefMut 可用，因为 i32: Unpin
    println!("    Pin<&mut i32> 里改值后 = {}", *pinned);
    pinned.set(100); // `set`：用新值整体替换（旧值就地 drop）
    println!("    set(100) 后 = {}", *pinned);
    let r: &mut i32 = pinned.as_mut().get_mut(); // Unpin => 可以安全拿回 &mut
    *r += 1;
    println!("    get_mut 之后继续改 = {x}");
    let boxed = Box::pin(String::from("hello"));
    let s: Box<String> = Pin::into_inner(boxed); // Unpin => 拆掉 Pin 外壳，拿回里面的指针 Box<String>
    println!("    Pin::into_inner 拿回 Box<String>：{s:?}\n");

    // -----------------------------------------------------------------------
    println!("[3] 对 !Unpin 类型：Box::pin（堆）与 pin!（栈）");
    let unmovable = Unmovable {
        name: "栈上的值",
        _pin: PhantomPinned,
    };
    // let p = Pin::new(&mut unmovable);
    //   ^ 取消注释：error[E0277]: `PhantomPinned` cannot be unpinned
    //     （Pin::new 要求 T: Unpin；安全地钉住 !Unpin 值只有 Box::pin 和 pin! 两条路）

    // 路径 A：pin! 宏——把值“钉”在当前栈帧，得到 Pin<&mut T>，不分配内存。
    // 值被宏内部的隐藏变量遮蔽，你再也拿不到它的所有权，所以不可能再移动它。
    let on_stack: Pin<&mut Unmovable> = pin!(unmovable);
    println!(
        "    pin! 得到 Pin<&mut Unmovable>，通过 Deref 只读访问：name = {}",
        on_stack.name
    );

    // 路径 B：Box::pin——放到堆上，得到 Pin<Box<T>>。
    let on_heap: Pin<Box<Unmovable>> = Box::pin(Unmovable {
        name: "堆上的值",
        _pin: PhantomPinned,
    });
    let addr_before = &*on_heap as *const Unmovable as usize;
    // 把 Pin<Box<_>> 移进 Vec、再移出来：搬的只是栈上那个指针，堆里的值纹丝不动。
    let holder = vec![on_heap];
    let on_heap = holder.into_iter().next().unwrap();
    let addr_after = &*on_heap as *const Unmovable as usize;
    println!(
        "    Box::pin：名字 = {}；搬来搬去后堆上地址没变: {}",
        on_heap.name,
        addr_before == addr_after
    );

    // 对比：普通的“搬进 Box”会让值换地址（栈 -> 堆）。
    let plain = [1u8; 4];
    let plain_addr = &plain as *const _ as usize;
    let moved = Box::new(plain);
    let moved_addr = &*moved as *const _ as usize;
    println!(
        "    对比：把栈上的数组 move 进 Box 后地址变了: {}\n",
        plain_addr != moved_addr
    );

    // -----------------------------------------------------------------------
    println!("[4] 自引用结构：没有 Pin 保护 vs 有 Pin 保护");
    println!("    (a) Naive（Unpin，可以被 swap）：");
    let mut a = Naive::new_uninit("甲");
    let mut b = Naive::new_uninit("乙");
    a.init(); // a.ptr 指向 a.data
    b.init(); // b.ptr 指向 b.data
    println!(
        "        swap 之前：a.data = {}，a.via_ptr() = {}",
        a.data,
        a.via_ptr()
    );
    swap(&mut a, &mut b); // 整个结构体（连同 ptr 的值）互换了位置，但 ptr 里的地址没跟着更新
    println!(
        "        swap 之后：a.data = {}，a.via_ptr() = {}   <- 不一致！指针还指着原来的位置",
        a.data,
        a.via_ptr()
    );

    println!("    (b) SelfRef（!Unpin + Pin<Box>）：");
    let mut p1 = SelfRef::new("丙");
    let p2 = SelfRef::new("丁");
    println!(
        "        p1.data = {}，p1.via_ptr() = {}",
        p1.as_ref().data(),
        p1.as_ref().via_ptr()
    );
    // 搬动 Pin<Box<_>> 本身没问题（只搬指针），自引用依然正确：
    let moved_p2 = [p2];
    println!(
        "        p2 被搬进数组后：data = {}，via_ptr() = {}",
        moved_p2[0].as_ref().data(),
        moved_p2[0].as_ref().via_ptr()
    );
    // 想 swap 两个 SelfRef？编译器拒绝（取消注释试试）：
    // swap(&mut *p1, &mut *moved_p2[0]);
    //   error[E0596]: cannot borrow data in dereference of `Pin<Box<SelfRef>>` as mutable
    //   = help: trait `DerefMut` is required to modify through a dereference, but it is not implemented for `Pin<Box<SelfRef>>`
    // 通过 `as_mut()` 也只能拿到 Pin<&mut SelfRef>；`get_mut()` 要求 Unpin，同样 E0277。
    let _ = p1.as_mut(); // 仅演示 as_mut 存在：得到 Pin<&mut SelfRef>
    println!();

    // -----------------------------------------------------------------------
    println!("[5] 异构 future 放进同一个 Vec：Vec<Pin<Box<dyn Future<Output = ()>>>>");
    println!(
        "    size_of::<Pin<Box<dyn Future<Output = ()>>>>() = {} 字节（胖指针：数据指针 + vtable 指针）",
        size_of::<Pin<Box<dyn Future<Output = ()>>>>()
    );
    let mut futs: Vec<Pin<Box<dyn Future<Output = ()>>>> = Vec::new();
    // 三个完全不同类型的 future：手写的 YieldN、async 块、捕获了 String 的 async move 块。
    futs.push(Box::pin(YieldN(2)));
    futs.push(Box::pin(async {
        YieldN(1).await;
        println!("      [async 块 #1] 在第 2 轮完成");
    }));
    let label = String::from("捕获了 String 的块");
    futs.push(Box::pin(async move {
        YieldN(3).await;
        println!("      [async move 块 #2] {label} 在第 4 轮完成");
    }));
    println!("    装进 Vec 的 future 数量 = {}", futs.len());

    // 手写的最简“join_all”：每一轮把所有未完成的 future 都 poll 一遍。
    let mut cx = Context::from_waker(Waker::noop());
    let mut round = 0;
    while !futs.is_empty() {
        round += 1;
        let before = futs.len();
        // retain_mut：返回 true 保留（仍 Pending），false 移除（已 Ready）。
        futs.retain_mut(|f| f.as_mut().poll(&mut cx).is_pending());
        println!(
            "    第 {round} 轮：poll 了 {before} 个，剩余 {}",
            futs.len()
        );
    }
    println!("    （执行器的任务队列、futures::join_all 内部都是这个结构）\n");

    // -----------------------------------------------------------------------
    println!("[6] 手写 pin 投影：Counted<F> 给任意 future 数 poll 次数");
    // async 块是 !Unpin，所以能 poll 它的包装器也必须正确处理 Pin。
    let (v, polls) = block_on(Counted {
        inner: async {
            YieldN(2).await;
            "完成"
        },
        polls: 0,
    });
    println!("    inner 结果 = {v}，被 poll 了 {polls} 次（2 次 Pending + 1 次 Ready）");
    println!(
        "    Counted<YieldN> Unpin = {}；Counted<async 块> Unpin = {}（auto trait 随内部类型传播）\n",
        is_unpin!(Counted {
            inner: YieldN(0),
            polls: 0
        }),
        is_unpin!(Counted {
            inner: async {},
            polls: 0
        })
    );

    // -----------------------------------------------------------------------
    println!("[7] API 速查（行内演示）");
    let mut v = 5;
    let mut p = Pin::new(&mut v);
    println!(
        "    Pin::new(&mut v)            需要 T: Unpin           -> {}",
        *p
    );
    p.as_mut().set(6);
    println!(
        "    p.as_mut().set(x)           任意 T 都可以 set        -> {}",
        *p
    );
    println!(
        "    p.as_ref() / p.get_ref()    拿共享引用，任意 T 可用   -> {}",
        p.as_ref().get_ref()
    );
    println!(
        "    p.get_mut()                 需要 Unpin               -> {}",
        p.get_mut()
    );
    println!("    Pin::new_unchecked / get_unchecked_mut / map_unchecked_mut 是 unsafe：");
    println!("    调用者保证“之后不再移动这个值”（见 [4][6]）。");

    println!("\n===== 完 =====");
}
