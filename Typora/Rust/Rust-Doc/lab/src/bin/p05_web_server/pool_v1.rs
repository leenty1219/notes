//! 第一版线程池：对应官方 21-02。只管"把任务分给 worker"，没有优雅关闭。
//! 缺点：ThreadPool 被丢弃时，worker 线程是"野"的——没人 join 它们，
//! 主线程退出时可能还在干活的任务会被直接砍掉。第二版（pool.rs）修这个问题。

use std::sync::{Arc, Mutex, mpsc};
use std::thread;

/// 任务 = 一个只会被调用一次、能跨线程发送、不借用局部变量的闭包。
/// FnOnce：调用一次（会 move 走捕获的变量）；Send：能送到别的线程；'static：不借用栈。
type Job = Box<dyn FnOnce() + Send + 'static>;

pub struct ThreadPool {
    _workers: Vec<thread::JoinHandle<()>>,
    sender: mpsc::Sender<Job>,
}

impl ThreadPool {
    pub fn new(size: usize) -> ThreadPool {
        assert!(size > 0);
        let (sender, receiver) = mpsc::channel::<Job>();
        // Receiver 不能 clone（mpsc = 多生产者单消费者），
        // 所以用 Arc<Mutex<_>> 让多个 worker 轮流去取。
        let receiver = Arc::new(Mutex::new(receiver));
        let mut workers = Vec::with_capacity(size);
        for id in 0..size {
            let receiver = Arc::clone(&receiver);
            workers.push(thread::spawn(move || {
                loop {
                    // 注意：lock() 的临时 guard 在这条语句末尾就释放了，
                    // 这样执行任务时不会占着锁，别的 worker 才能同时取任务。
                    let message = receiver.lock().unwrap().recv();
                    match message {
                        Ok(job) => {
                            println!("    [v1] worker {id} 拿到任务");
                            job();
                        }
                        // 所有 sender 都没了 => 通道关闭 => 收工
                        Err(_) => break,
                    }
                }
            }));
        }
        ThreadPool {
            _workers: workers,
            sender,
        }
    }

    pub fn execute<F>(&self, f: F)
    where
        F: FnOnce() + Send + 'static,
    {
        self.sender.send(Box::new(f)).unwrap();
    }
}
