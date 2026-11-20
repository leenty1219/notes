//! # c21_job_boxing：线程池背后的三件套（官方 21-02）
//!   1. `Box<dyn FnOnce() + Send + 'static>`：把"不同类型的闭包"装进同一个类型
//!   2. `mpsc::channel`：任务队列
//!   3. `Arc<Mutex<Receiver<_>>>`：多个 worker 共享同一个接收端
//!
//! 运行：`cargo run -p lab --bin c21_job_boxing`
//! 观察：4 个 worker 抢 8 个任务，哪个 worker 抢到哪个任务每次运行都可能不同；
//!       但每个任务恰好执行一次。
//!
//! 试着改改：
//! 1. 把 Job 的 `+ Send` 删掉：编译错误 E0277（`dyn FnOnce()` cannot be sent between threads safely）。
//! 2. 把 Job 的 `+ 'static` 删掉后在闭包里借用局部变量 `counter`：看错误从哪里冒出来（E0597 或 E0373）。
//! 3. 把 worker 里的 `let job = rx.lock().unwrap().recv();` 改成
//!    `while let Ok(job) = rx.lock().unwrap().recv() { job() }`，worker 会在执行任务期间一直占着锁，
//!    实际退化成"一次只有一个 worker 在跑"（经典坑，见 ch21 文档）。
//! 4. 把 `drop(tx)` 注释掉：程序不会结束（worker 永远等新任务），Ctrl-C 终止。

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::thread;
use std::time::Duration;

type Job = Box<dyn FnOnce() + Send + 'static>;

fn main() {
    let (tx, rx) = mpsc::channel::<Job>();
    let rx = Arc::new(Mutex::new(rx));
    let done = Arc::new(AtomicUsize::new(0));

    println!("[步骤 1] 启动 4 个 worker");
    let workers: Vec<_> = (0..4)
        .map(|_| {
            let rx = Arc::clone(&rx);
            thread::spawn(move || {
                loop {
                    // 临时 guard 在 `;` 处释放：拿到任务后不再占锁
                    let job = rx.lock().unwrap().recv();
                    match job {
                        Ok(job) => {
                            job();
                        }
                        Err(_) => break,
                    }
                }
            })
        })
        .collect();

    println!("[步骤 2] 投递 8 个任务（各是不同的闭包类型，Box<dyn FnOnce> 抹平差异）");
    for n in 0..8 {
        let done = Arc::clone(&done);
        let name = format!("任务#{n}"); // 闭包 move 走 name 的所有权，只能调用一次 => FnOnce
        tx.send(Box::new(move || {
            thread::sleep(Duration::from_millis(30));
            println!("  {name} 在线程 {:?} 上执行完毕", thread::current().id());
            done.fetch_add(1, Ordering::SeqCst);
        }))
        .unwrap();
    }

    println!("[步骤 3] drop(tx)：关闭通道，worker 收到 Err 后退出");
    drop(tx);
    for w in workers {
        w.join().unwrap();
    }
    println!("[步骤 4] 完成任务数 = {}", done.load(Ordering::SeqCst));
}
