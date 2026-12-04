//! # c16_mutex_arc_counter：Arc<Mutex<T>> 多线程共享可变状态
//!
//! 运行：`cargo run -p lab --bin c16_mutex_arc_counter`
//!
//! 对应文档：`docs/ch16-concurrency.md` →「在线程间共享 Mutex / 原子引用计数 Arc<T>」
//!
//! ## 观察什么
//! - 官方的 10 线程计数器：`Arc<Mutex<i32>>`。Arc 管「谁拥有」，Mutex 管「谁在改」。
//! - `Arc::strong_count` 随 clone / drop 变化；线程结束后引用计数回落。
//! - 收集结果有两种套路：共享 `Arc<Mutex<Vec<T>>>`，或者让线程把结果经 channel / join 返回。
//! - `Arc<T>` 内部是只读的；想「写时复制」用 `Arc::make_mut`，想在没有别人时拿回所有权用 `Arc::try_unwrap`/`Arc::into_inner`。
//!
//! ## 试着改改
//! 1. 步骤 1：把 `Arc` 换成 `std::rc::Rc` → 编译错误 E0277（`Rc<Mutex<i32>>` cannot be sent between threads safely）。
//! 2. 步骤 1：删掉 `Arc::clone`，在循环里直接 move `counter` → 编译错误 E0382（value moved into closure in previous iteration of loop）。
//! 3. 步骤 1：把线程数改成 1000，结果仍然是准确的 1000——这就是互斥的意义。
//! 4. 步骤 5：在 `Arc::try_unwrap(...)` 之前故意多留一个 clone，看 `Err(arc)` 把 Arc 还给你。
//! 5. 步骤 2：把 `Mutex<HashMap>` 换成 `HashMap` 直接放进 `Arc` 然后 `insert` → 编译错误 E0596（cannot borrow data in an `Arc` as mutable）。

use std::collections::HashMap;
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::thread;

fn step(n: u32, title: &str) {
    println!("\n── [{n}] {title} ──");
}

fn main() {
    step(1, "官方例子：10 个线程给同一个计数器 +1");
    let counter = Arc::new(Mutex::new(0));
    let mut handles = vec![];
    for _ in 0..10 {
        let counter = Arc::clone(&counter); // 引用计数 +1，数据不拷贝
        let handle = thread::spawn(move || {
            let mut num = counter.lock().unwrap();
            *num += 1;
        }); // num（守卫）在这里 drop → 解锁；counter（Arc）也在这里 drop → 计数 -1
        handles.push(handle);
    }
    for handle in handles {
        handle.join().unwrap();
    }
    println!("  Result: {}", *counter.lock().unwrap());
    println!(
        "  所有线程结束后 strong_count = {}",
        Arc::strong_count(&counter)
    );

    step(2, "引用计数的变化轨迹");
    let shared = Arc::new(Mutex::new(HashMap::<String, u32>::new()));
    println!("  创建后: strong = {}", Arc::strong_count(&shared));
    let a = Arc::clone(&shared);
    let b = Arc::clone(&shared);
    println!("  clone 两次后: strong = {}", Arc::strong_count(&shared));
    let ta = thread::spawn(move || {
        for w in ["rust", "swift", "rust"] {
            *a.lock().unwrap().entry(w.to_string()).or_insert(0) += 1;
        }
    });
    let tb = thread::spawn(move || {
        for w in ["rust", "go", "swift"] {
            *b.lock().unwrap().entry(w.to_string()).or_insert(0) += 1;
        }
    });
    ta.join().unwrap();
    tb.join().unwrap();
    println!("  线程结束后: strong = {}", Arc::strong_count(&shared));
    let mut pairs: Vec<_> = shared
        .lock()
        .unwrap()
        .iter()
        .map(|(k, v)| (k.clone(), *v))
        .collect();
    pairs.sort(); // HashMap 遍历顺序不固定，排序后输出稳定
    println!("  词频（两个线程合并）: {pairs:?}");

    step(3, "收集结果的两种套路：共享 Vec vs channel");
    // 套路 A：Arc<Mutex<Vec<T>>>，大家都往同一个 Vec 里 push
    let bucket = Arc::new(Mutex::new(Vec::new()));
    let hs: Vec<_> = (0..4)
        .map(|i| {
            let bucket = Arc::clone(&bucket);
            thread::spawn(move || bucket.lock().unwrap().push(i * i))
        })
        .collect();
    hs.into_iter().for_each(|h| h.join().unwrap());
    let mut a_res = bucket.lock().unwrap().clone();
    a_res.sort();

    // 套路 B：每个线程把结果发给 channel，主线程收（没有共享可变状态，不需要锁）
    let (tx, rx) = mpsc::channel();
    for i in 0..4 {
        let tx = tx.clone();
        thread::spawn(move || tx.send(i * i).unwrap());
    }
    drop(tx);
    let mut b_res: Vec<i32> = rx.iter().collect();
    b_res.sort();

    // 套路 C：什么都不共享，直接用 join 的返回值（最简单，能用就用它）
    let c_res: Vec<i32> = (0..4)
        .map(|i| thread::spawn(move || i * i))
        .collect::<Vec<_>>()
        .into_iter()
        .map(|h| h.join().unwrap())
        .collect();
    println!("  A 共享 Vec: {a_res:?}");
    println!("  B channel : {b_res:?}");
    println!("  C join 返回: {c_res:?}");

    step(
        4,
        "Arc<T> 是只读的：Arc::make_mut（写时复制）与 Arc::get_mut",
    );
    let mut data = Arc::new(vec![1, 2, 3]);
    println!(
        "  独占时 get_mut 成功: {}",
        Arc::get_mut(&mut data).is_some()
    );
    let other = Arc::clone(&data);
    println!(
        "  有别人共享时 get_mut 失败: {}",
        Arc::get_mut(&mut data).is_none()
    );
    Arc::make_mut(&mut data).push(4); // 有共享 → 先克隆一份数据，我的 Arc 指向新副本
    println!("  make_mut 之后 data = {data:?}, 另一个句柄仍是 {other:?}");
    println!(
        "  两个 Arc 指向同一块内存吗? {}",
        Arc::ptr_eq(&data, &other)
    );

    step(5, "拿回所有权：Arc::try_unwrap / Arc::into_inner");
    let total = Arc::new(Mutex::new(0));
    let hs: Vec<_> = (1..=5)
        .map(|i| {
            let total = Arc::clone(&total);
            thread::spawn(move || *total.lock().unwrap() += i)
        })
        .collect();
    for h in hs {
        h.join().unwrap();
    }
    // 此时只剩主线程这一个 Arc，可以安全地「拆包」：Arc → Mutex → i32
    let mutex = Arc::try_unwrap(total).expect("还有别人持有 Arc");
    let value = mutex.into_inner().unwrap();
    println!("  拆包后的最终值 = {value}");

    let x = Arc::new(5);
    let y = Arc::clone(&x);
    // 还有别的 Arc：try_unwrap 把 Arc 原样还给你（Err），不会丢
    println!("  还有共享时 try_unwrap => {:?}", Arc::try_unwrap(x));
    println!("  只剩一个时 into_inner => {:?}", Arc::into_inner(y));

    step(6, "共享的是结构体：锁放在字段里（细粒度）");
    struct Stats {
        hits: Mutex<u64>,
        misses: Mutex<u64>, // 两把锁：更新 hits 不会挡住更新 misses
    }
    let stats = Arc::new(Stats {
        hits: Mutex::new(0),
        misses: Mutex::new(0),
    });
    let hs: Vec<_> = (0..4)
        .map(|i| {
            let stats = Arc::clone(&stats);
            thread::spawn(move || {
                for n in 0..100 {
                    if (n + i) % 4 == 0 {
                        *stats.hits.lock().unwrap() += 1;
                    } else {
                        *stats.misses.lock().unwrap() += 1;
                    }
                }
            })
        })
        .collect();
    for h in hs {
        h.join().unwrap();
    }
    let (h, m) = (*stats.hits.lock().unwrap(), *stats.misses.lock().unwrap());
    println!(
        "  hits = {h}, misses = {m}, 合计 = {}（4 线程 × 100 次）",
        h + m
    );
}
