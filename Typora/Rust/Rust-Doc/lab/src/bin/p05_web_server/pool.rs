//! 第二版线程池：对应官方 21-03。实现 Drop，丢弃时等所有 worker 把手头任务干完。
//!
//! 关键技巧：
//! 1. sender 放进 Option，Drop 里 `take()` 出来 drop 掉 => 通道关闭 => worker 的 recv() 返回 Err。
//! 2. thread 句柄也放进 Option，Drop 里 `take()` 出来才能 join（join 需要拿走所有权）。

use std::sync::{Arc, Mutex, mpsc};
use std::thread;

type Job = Box<dyn FnOnce() + Send + 'static>;

struct Worker {
    id: usize,
    thread: Option<thread::JoinHandle<()>>,
}

impl Worker {
    fn new(id: usize, receiver: Arc<Mutex<mpsc::Receiver<Job>>>) -> Worker {
        let thread = thread::spawn(move || {
            loop {
                let message = receiver.lock().unwrap().recv();
                match message {
                    Ok(job) => {
                        println!("    [v2] worker {id} 拿到任务");
                        job();
                    }
                    Err(_) => {
                        println!("    [v2] worker {id} 发现通道已关闭，退出");
                        break;
                    }
                }
            }
        });
        Worker {
            id,
            thread: Some(thread),
        }
    }
}

pub struct ThreadPool {
    workers: Vec<Worker>,
    sender: Option<mpsc::Sender<Job>>,
}

impl ThreadPool {
    pub fn new(size: usize) -> ThreadPool {
        assert!(size > 0);
        let (sender, receiver) = mpsc::channel();
        let receiver = Arc::new(Mutex::new(receiver));
        let workers = (0..size)
            .map(|id| Worker::new(id, Arc::clone(&receiver)))
            .collect();
        ThreadPool {
            workers,
            sender: Some(sender),
        }
    }

    pub fn execute<F>(&self, f: F)
    where
        F: FnOnce() + Send + 'static,
    {
        self.sender.as_ref().unwrap().send(Box::new(f)).unwrap();
    }
}

impl Drop for ThreadPool {
    fn drop(&mut self) {
        // 先关通道，再 join；顺序反了会死锁（worker 永远等新任务）。
        drop(self.sender.take());
        for worker in &mut self.workers {
            println!("    [v2] 等待 worker {} 收工…", worker.id);
            if let Some(thread) = worker.thread.take() {
                thread.join().unwrap();
            }
        }
    }
}
