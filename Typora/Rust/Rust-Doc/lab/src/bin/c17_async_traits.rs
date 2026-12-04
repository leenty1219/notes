//! # c17_async_traits：async 块、async 闭包、trait 里的 async fn、递归、`dyn Future`
//!
//! 运行：`cargo run -p lab --bin c17_async_traits`
//!
//! 观察（输出里的 `[1]`…`[6]`）：
//! - [1] `async {}`（借用）和 `async move {}`（拿走所有权）的区别；块里用 `?` 要给 `Ok` 标类型；
//!   返回 `impl Future` 的普通 `fn` **会在调用时先执行函数体里 async 块之外的代码**，
//!   而 `async fn` 则整个函数体都是惰性的。
//! - [2] 异步闭包 `async |x| ...`（Rust 1.85 稳定）与 `AsyncFn` / `AsyncFnMut` / `AsyncFnOnce` 三个 trait，
//!   对应 `Fn` / `FnMut` / `FnOnce`；以及它为什么比 `|x| async move {...}` 强。
//! - [3] trait 里直接写 `async fn`（Rust 1.75 稳定）；用具体类型时一切正常。
//! - [4] **Send 的坑**：在泛型代码里 `spawn` 一个调用 trait 里 `async fn` 的 future，
//!   编译器无法证明它是 `Send`；解法是把方法声明写成 `fn get(&self) -> impl Future<Output = T> + Send`。
//! - [5] 异步递归必须在递归调用处 `Box::pin`（否则 future 大小无穷大，E0733）。
//! - [6] `async fn` 的 trait 不是 dyn 兼容的（E0038）；要用 trait 对象就手写
//!   `-> Pin<Box<dyn Future<Output = T> + Send + 'a>>`，社区的 `async-trait` 宏就是自动帮你做这件事。
//!
//! ## 试着改改
//! 1. 在 [1] 里把 `let owned = async move {...}` 之后再用一次 `name`：编译错误 E0382（`name` 已被 async move 块拿走）。
//! 2. 把 `make_greeting` 里的 `async move` 改成 `async`（去掉 move）：编译错误 E0373
//!    （async block may outlive the current function, but it borrows `s`）。
//! 3. 把 [5] 的 `Box::pin(fib(n - 1))` 改成直接 `fib(n - 1)`：编译错误 E0733（recursion in an async fn requires boxing）。
//! 4. 在 [6] 里写 `let b: Box<dyn Store> = Box::new(MemStore::sample());`：编译错误 E0038（`Store` is not dyn compatible，
//!    因为方法 `get` 是 `async`）。
//! 5. 取消注释 [4] 里的 `broken_generic_spawn`：编译错误（无错误码）“future cannot be sent between threads safely”。
//! 6. 在 [2] 里把 `async || { count += 1; count }` 改成 `|| async { count += 1; count }`：
//!    编译错误（无错误码）“captured variable cannot escape `FnMut` closure body”——这正是 async 闭包要解决的问题。

use std::collections::HashMap;
use std::pin::{Pin, pin};
use std::task::{Context, Poll, Waker};

// ---------------------------------------------------------------------------
// 小工具：block_on（空 Waker + 忙等）、YieldOnce、spawn_send
// ---------------------------------------------------------------------------

fn block_on<F: Future>(fut: F) -> F::Output {
    let mut fut = pin!(fut);
    let mut cx = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(v) = fut.as_mut().poll(&mut cx) {
            return v;
        }
    }
}

/// 第一次 poll 返回 Pending，第二次 Ready：制造一个真实的 `.await` 暂停点。
struct YieldOnce(bool);

impl Future for YieldOnce {
    type Output = ();
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        if self.0 {
            Poll::Ready(())
        } else {
            self.0 = true;
            cx.waker().wake_by_ref();
            Poll::Pending
        }
    }
}

fn yield_once() -> YieldOnce {
    YieldOnce(false)
}

/// 假装的 `tokio::spawn`：这里只关心它的 **约束**——`Send + 'static`。
/// 多线程运行时可能在任意线程 poll 任务，所以任务 future 必须 `Send`。
/// 真正执行仍然用 block_on，不会开线程。
fn spawn_send<F>(fut: F) -> F::Output
where
    F: Future + Send + 'static,
{
    block_on(fut)
}

// ---------------------------------------------------------------------------
// [1] async 块、捕获、返回 impl Future
// ---------------------------------------------------------------------------

/// 返回 `async move` 块：块拿走 `s`，所以能活得比函数更久。
/// 去掉 `move` => E0373（块借用了局部变量 s，却要被返回）。
#[allow(clippy::manual_async_fn)] // 故意写成“脱糖”形式，用来和 async fn 对照
fn make_greeting(s: String) -> impl Future<Output = usize> {
    async move {
        yield_once().await;
        s.len()
    }
}

/// 普通 fn 返回 `impl Future`：函数体里 async 块 **之外** 的语句在调用时就执行（急切）。
fn eager_prefix(x: i32) -> impl Future<Output = i32> {
    println!("    （普通 fn）这行在“调用”时立刻执行");
    async move {
        println!("    （async 块）这行要等 poll 才执行");
        x + 1
    }
}

/// `async fn`：从第一行起都是惰性的。
async fn all_lazy(x: i32) -> i32 {
    println!("    （async fn）这行要等 poll 才执行");
    x + 1
}

// ---------------------------------------------------------------------------
// [2] 异步闭包
// ---------------------------------------------------------------------------

/// `AsyncFn(i32) -> i32` 等价于“可多次调用、调用返回 future、不改变捕获状态”的 `Fn`。
async fn call_twice<F: AsyncFn(i32) -> i32>(f: F) -> i32 {
    f(1).await + f(2).await
}

/// `AsyncFnMut`：可多次调用，但可能修改捕获状态。
async fn call_three_times<F: AsyncFnMut() -> u32>(mut f: F) -> Vec<u32> {
    vec![f().await, f().await, f().await]
}

/// `AsyncFnOnce`：只能调用一次，可以把捕获的值移出去。
async fn call_once<F: AsyncFnOnce() -> String>(f: F) -> String {
    f().await
}

// ---------------------------------------------------------------------------
// [3] trait 里的 async fn
// ---------------------------------------------------------------------------

trait Store {
    async fn get(&self, key: &str) -> Option<String>;
}

struct MemStore {
    map: HashMap<&'static str, &'static str>,
}

impl MemStore {
    fn sample() -> Self {
        MemStore {
            map: HashMap::from([("lang", "Rust"), ("book", "TRPL")]),
        }
    }
}

impl Store for MemStore {
    async fn get(&self, key: &str) -> Option<String> {
        yield_once().await; // 假装在做 IO
        self.map.get(key).map(|v| v.to_string())
    }
}

/// 泛型地使用 trait 里的 async fn：完全没问题，只要不 spawn。
async fn show<S: Store>(store: &S, key: &str) -> String {
    match store.get(key).await {
        Some(v) => format!("{key} => {v}"),
        None => format!("{key} => (无)"),
    }
}

// ---------------------------------------------------------------------------
// [4] Send 的坑与解法
// ---------------------------------------------------------------------------

// 取消注释即可看到编译错误（实测 rustc 1.97.1，无错误码）：
//
// fn broken_generic_spawn<S: Store + Send + Sync + 'static>(s: S) -> Option<String> {
//     spawn_send(async move { s.get("lang").await })
// }
//
//   error: future cannot be sent between threads safely
//   = help: within `{async block}`, the trait `Send` is not implemented for `impl Future<Output = Option<String>>`
//   note: future is not `Send` as it awaits another future which is not `Send`
//   help: `Send` can be made part of the associated future's guarantees for all implementations of `Store::get`
//         trait Store { fn get(&self) -> impl std::future::Future<Output = u32> + Send; }
//
// 原因：`S` 是泛型，编译器只知道 `S::get` 返回“某个 impl Future”，不知道它是不是 Send。
// 而对 **具体类型**（如 MemStore），编译器看得见真实的 future 类型，Send 会自动推导出来，所以没问题。

/// 解法：在 trait 里把方法写成 `fn ... -> impl Future<Output = T> + Send`。
/// 实现者依然可以写成 `async fn`，只要实际 future 是 Send 即可。
trait SendStore {
    fn get_send(&self, key: &str) -> impl Future<Output = Option<String>> + Send;
}

impl SendStore for MemStore {
    async fn get_send(&self, key: &str) -> Option<String> {
        yield_once().await;
        self.map.get(key).map(|v| v.to_string())
    }
}

/// 现在泛型 spawn 通过了：编译器知道 `S::get_send(..)` 返回的 future 是 Send。
fn generic_spawn<S: SendStore + Send + Sync + 'static>(s: S) -> Option<String> {
    spawn_send(async move { s.get_send("lang").await })
}

// ---------------------------------------------------------------------------
// [5] 异步递归
// ---------------------------------------------------------------------------

/// 递归调用处必须 `Box::pin`：否则 future 要“包含自己”，大小无穷（E0733）。
/// 自 Rust 1.77 起直接在 async fn 里递归并装箱就可以；以前要写成返回 `Pin<Box<dyn Future>>` 的普通 fn。
async fn fib(n: u32) -> u64 {
    if n < 2 {
        n as u64
    } else {
        Box::pin(fib(n - 1)).await + Box::pin(fib(n - 2)).await
    }
}

/// 老写法（1.77 之前唯一的写法）：返回装箱的 trait 对象。
fn fib_old(n: u32) -> Pin<Box<dyn Future<Output = u64>>> {
    Box::pin(async move {
        if n < 2 {
            n as u64
        } else {
            fib_old(n - 1).await + fib_old(n - 2).await
        }
    })
}

// ---------------------------------------------------------------------------
// [6] dyn Future 与 dyn 兼容
// ---------------------------------------------------------------------------

/// dyn 兼容的版本：不用 `async fn`，手写返回 `Pin<Box<dyn Future + Send + 'a>>`。
/// 生命周期 `'a` 同时绑定 `&self` 和 `key`，因为装箱的 async 块两者都借用。
trait DynStore {
    fn get_dyn<'a>(
        &'a self,
        key: &'a str,
    ) -> Pin<Box<dyn Future<Output = Option<String>> + Send + 'a>>;
}

impl DynStore for MemStore {
    fn get_dyn<'a>(
        &'a self,
        key: &'a str,
    ) -> Pin<Box<dyn Future<Output = Option<String>> + Send + 'a>> {
        Box::pin(async move {
            yield_once().await;
            self.map.get(key).map(|v| v.to_string())
        })
    }
}

/// 另一个实现者：永远返回常量。
struct ConstStore(&'static str);

impl DynStore for ConstStore {
    fn get_dyn<'a>(
        &'a self,
        _key: &'a str,
    ) -> Pin<Box<dyn Future<Output = Option<String>> + Send + 'a>> {
        Box::pin(async move { Some(self.0.to_string()) })
    }
}

fn main() {
    println!("===== c17_async_traits =====\n");

    // -----------------------------------------------------------------------
    println!("[1] async 块 vs async move 块，以及 `?`");
    let name = String::from("Ferris");

    // 不带 move：块借用 `name`（块的类型里存着 &String）。创建之后 `name` 依然能读。
    let borrowing = async { name.len() };
    println!("    块创建后 name 仍可读：{name}");
    let n1 = block_on(borrowing);
    println!("    借用型块的结果 = {n1}");

    // 带 move：块拿走所有权，之后 `name` 不能再用（E0382）。
    let owned = async move {
        yield_once().await;
        format!("{name}，欢迎")
    };
    // println!("{name}");   // <- 取消注释：error[E0382]: borrow of moved value: `name`
    println!("    async move 块的结果 = {}", block_on(owned));

    // 返回 impl Future 的函数
    println!(
        "    make_greeting 的结果 = {}",
        block_on(make_greeting("rustacean".into()))
    );

    // async 块里使用 `?`：块的返回类型无法从 `?` 推断出错误类型，
    // 需要在末尾写 `Ok::<_, E>(..)`（turbofish）告诉编译器。
    let parse = |s: &'static str| {
        block_on(async move {
            let v: i32 = s.parse().map_err(|e| format!("解析 {s:?} 失败：{e}"))?;
            Ok::<i32, String>(v * 2)
        })
    };
    println!("    块里用 ?：parse(\"21\") = {:?}", parse("21"));
    println!("    块里用 ?：parse(\"x\")  = {:?}", parse("x"));

    println!("    -- 调用 `fn -> impl Future`：函数体里 async 块外的代码立刻执行 --");
    let f = eager_prefix(1);
    println!("    （main）eager_prefix(1) 调用完毕，future 还没被 poll");
    println!("    结果 = {}", block_on(f));
    println!("    -- 调用 `async fn`：什么都不会发生，直到 poll --");
    let f = all_lazy(1);
    println!("    （main）all_lazy(1) 调用完毕，future 还没被 poll");
    println!("    结果 = {}\n", block_on(f));

    // -----------------------------------------------------------------------
    println!("[2] 异步闭包 async |x| ... 与 AsyncFn* 三兄弟");
    let double = async |x: i32| {
        yield_once().await;
        x * 2
    };
    println!(
        "    AsyncFn：call_twice(|x| x*2) = {}",
        block_on(call_twice(double))
    );

    let mut count = 0;
    // 异步闭包可以借用并修改捕获的 `count`，每次调用返回的 future 还能“借着闭包的状态”活着。
    // 同样的事用 `|| async { count += 1; count }` 做不到（见文件头“试着改改”#6）。
    let counter = async || {
        yield_once().await;
        count += 1;
        count
    };
    println!(
        "    AsyncFnMut：连续调用三次 = {:?}",
        block_on(call_three_times(counter))
    );
    println!("    闭包用完后，外面的 count = {count}（闭包确实改了外面的变量）");

    let owned = String::from("owned");
    let once = async move || {
        yield_once().await;
        owned + "!" // 把捕获的 String 移出来：只能调用一次 => AsyncFnOnce
    };
    println!("    AsyncFnOnce：{}", block_on(call_once(once)));

    // 对比：老办法是“返回 future 的普通闭包”。
    let old_style = |x: i32| async move { x + 100 };
    println!(
        "    老办法 |x| async move {{ .. }} = {}\n",
        block_on(old_style(1))
    );

    // -----------------------------------------------------------------------
    println!("[3] trait 里的 async fn（具体类型 / 普通泛型都没问题）");
    let store = MemStore::sample();
    println!("    {}", block_on(show(&store, "lang")));
    println!("    {}", block_on(show(&store, "missing")));
    // 具体类型 + spawn：编译器能看到真实的 future 类型并自动推导出 Send。
    let v = spawn_send(async move { store.get("book").await });
    println!("    具体类型 spawn_send(...) = {v:?}\n");

    // -----------------------------------------------------------------------
    println!("[4] 泛型 + spawn 要求 Send：把 trait 方法写成 `-> impl Future + Send`");
    println!(
        "    generic_spawn(MemStore) = {:?}\n",
        generic_spawn(MemStore::sample())
    );

    // -----------------------------------------------------------------------
    println!("[5] 异步递归");
    println!(
        "    fib(10)     = {}（async fn + Box::pin）",
        block_on(fib(10))
    );
    println!(
        "    fib_old(10) = {}（返回 Pin<Box<dyn Future>> 的老写法）\n",
        block_on(fib_old(10))
    );

    // -----------------------------------------------------------------------
    println!("[6] dyn 兼容：Vec<Box<dyn DynStore>> + Vec<Pin<Box<dyn Future>>>");
    // let b: Box<dyn Store> = Box::new(MemStore::sample());
    //   ^ 取消注释：error[E0038]: the trait `Store` is not dyn compatible
    //     ...because method `get` is `async`
    let stores: Vec<Box<dyn DynStore>> =
        vec![Box::new(MemStore::sample()), Box::new(ConstStore("常量"))];
    for (i, s) in stores.iter().enumerate() {
        println!(
            "    stores[{i}].get_dyn(\"lang\") = {:?}",
            block_on(s.get_dyn("lang"))
        );
    }

    // future 本身的 trait 对象：不同类型的 future 装进同一个 Vec，统一成 Output = i32。
    let mut jobs: Vec<Pin<Box<dyn Future<Output = i32> + Send>>> = Vec::new();
    jobs.push(Box::pin(async { 1 }));
    jobs.push(Box::pin(async {
        yield_once().await;
        2
    }));
    jobs.push(Box::pin(std::future::ready(3)));
    let mut sum = 0;
    for job in jobs {
        sum += block_on(job); // Pin<Box<dyn Future>> 自己就是 Future，且 Unpin
    }
    println!("    三个不同类型的 future 依次执行，总和 = {sum}");

    println!("\n===== 完 =====");
}
