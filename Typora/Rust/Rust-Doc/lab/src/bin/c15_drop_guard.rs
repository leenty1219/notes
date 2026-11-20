//! # c15_drop_guard：RAII 守卫：用 Drop 保证「收尾一定发生」
//!
//! 运行：`cargo run -p lab --bin c15_drop_guard`
//!
//! ## 观察什么
//! - 计时守卫 `Timer`：创建时记起点，离开作用域时自动打印耗时，不管怎么离开（正常 / `?` / `return` / panic）。
//! - 缩进守卫 `Indent`：嵌套调用时日志自动缩进，离开自动恢复（用 `Cell` 保存深度）。
//! - 事务守卫 `Transaction`：默认「回滚」，只有显式 `commit()` 才算成功（scope guard 的经典形态）。
//! - 临时文件守卫 `TempFile`：在系统临时目录里创建文件，离开作用域时自动删除。
//! - 标准库里的守卫：`MutexGuard`、`RefCell` 的 `Ref`/`RefMut`、`File`，用法与上面完全一致。
//! - 守卫的陷阱：`let _ = guard();` 会立刻释放，必须绑定到有名字的变量（`_guard`）。
//!
//! ## 试着改改
//! 1. 把 `let _t = Timer::start(..)` 改成 `let _ = Timer::start(..)`，观察耗时变成 0 且立刻打印。
//! 2. 在 `process` 里的 `?` 之前再 `return Err(..)`，确认事务仍然回滚。
//! 3. 给 `Transaction` 加一个 `fn into_inner(self) -> Vec<String>`（消耗 self）并想想 Drop 怎么处理（会 E0509 吗？提示：用 `mem::take` 或 `ManuallyDrop`）。
//! 4. 把 `TempFile` 的 `drop` 里 `remove_file` 的 `let _ =` 去掉，看到 `unused_must_use` 警告，思考：Drop 里能不能返回 Result？（不能，所以要么吞掉要么记录日志。）

use std::cell::Cell;
use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{Duration, Instant};

fn step(n: u32, title: &str) {
    println!("\n── [{n}] {title} ──");
}

// ───────────────────────── 1. 计时守卫 ─────────────────────────
struct Timer {
    label: &'static str,
    start: Instant,
}

impl Timer {
    fn start(label: &'static str) -> Timer {
        println!("    ⏱  [{label}] 开始");
        Timer {
            label,
            start: Instant::now(),
        }
    }
}

impl Drop for Timer {
    fn drop(&mut self) {
        // 耗时每次不同，所以只打印「是否 >= 5ms」这种稳定的信息
        let elapsed: Duration = self.start.elapsed();
        println!(
            "    ⏱  [{}] 结束，耗时 >= 5ms：{}",
            self.label,
            elapsed >= Duration::from_millis(5)
        );
    }
}

fn slow_work(fail: bool) -> Result<u32, String> {
    let _t = Timer::start("slow_work"); // 注意要有名字，不能是 `_`
    std::thread::sleep(Duration::from_millis(6));
    if fail {
        return Err("失败了".into()); // 提前返回，Timer 仍会打印
    }
    Ok(42)
}

// ───────────────────────── 2. 缩进守卫 ─────────────────────────
thread_local! {
    static DEPTH: Cell<usize> = const { Cell::new(0) };
}

struct Indent;

impl Indent {
    fn enter(title: &str) -> Indent {
        log(&format!("进入 {title}"));
        DEPTH.with(|d| d.set(d.get() + 1));
        Indent
    }
}
impl Drop for Indent {
    fn drop(&mut self) {
        DEPTH.with(|d| d.set(d.get() - 1));
    }
}

fn log(msg: &str) {
    let depth = DEPTH.with(|d| d.get());
    println!("    {}{msg}", "  ".repeat(depth));
}

fn outer() {
    let _i = Indent::enter("outer");
    log("outer 干活");
    middle();
    log("outer 完事");
}
fn middle() {
    let _i = Indent::enter("middle");
    log("middle 干活");
    inner();
}
fn inner() {
    let _i = Indent::enter("inner");
    log("inner 干活");
}

// ───────────────────────── 3. 事务守卫（默认回滚） ─────────────────────────
struct Transaction<'a> {
    log: &'a std::cell::RefCell<Vec<String>>,
    pending: Vec<String>,
    committed: bool,
}

impl<'a> Transaction<'a> {
    fn begin(log: &'a std::cell::RefCell<Vec<String>>) -> Self {
        println!("    BEGIN");
        Transaction {
            log,
            pending: Vec::new(),
            committed: false,
        }
    }
    fn write(&mut self, row: &str) {
        self.pending.push(row.to_string());
    }
    /// commit 消耗 self：提交之后不可能再继续使用这个事务。
    fn commit(mut self) {
        self.log.borrow_mut().append(&mut self.pending);
        self.committed = true;
        println!("    COMMIT");
        // self 在这里离开作用域，Drop 看到 committed = true，什么都不做
    }
}
impl Drop for Transaction<'_> {
    fn drop(&mut self) {
        if !self.committed {
            println!("    ROLLBACK（丢弃 {} 条未提交的写入）", self.pending.len());
        }
    }
}

fn process(db: &std::cell::RefCell<Vec<String>>, ok: bool) -> Result<(), String> {
    let mut tx = Transaction::begin(db);
    tx.write("row-1");
    tx.write("row-2");
    if !ok {
        Err("中途出错")?; // ? 提前返回 → tx 被 drop → 自动回滚
    }
    tx.commit();
    Ok(())
}

// ───────────────────────── 4. 临时文件守卫 ─────────────────────────
struct TempFile {
    path: PathBuf,
}
impl TempFile {
    fn create(name: &str, content: &str) -> std::io::Result<TempFile> {
        let mut path = std::env::temp_dir();
        path.push(format!("c15_drop_guard_{}_{name}", std::process::id()));
        let mut f = fs::File::create(&path)?;
        f.write_all(content.as_bytes())?;
        Ok(TempFile { path })
    }
}
impl Drop for TempFile {
    fn drop(&mut self) {
        // Drop 里不能返回错误；失败时通常只能忽略或记日志
        let _ = fs::remove_file(&self.path);
        println!("    已清理临时文件");
    }
}

fn main() {
    step(1, "计时守卫：正常返回与提前返回都会收尾");
    println!("    slow_work(false) = {:?}", slow_work(false));
    println!("    slow_work(true)  = {:?}", slow_work(true));

    step(2, "缩进守卫：嵌套调用自动缩进，退出自动恢复");
    outer();
    log("回到 main，深度已恢复为 0");

    step(3, "事务守卫：不 commit 就回滚");
    let db = std::cell::RefCell::new(Vec::<String>::new());
    println!("    -- 成功路径 --");
    println!("    process(ok) = {:?}", process(&db, true));
    println!("    -- 失败路径 --");
    println!("    process(fail) = {:?}", process(&db, false));
    println!("    最终数据库内容：{:?}", db.borrow());

    step(4, "临时文件守卫：离开作用域自动删除");
    let kept_path;
    {
        let tf = TempFile::create("demo.txt", "hello guard").expect("创建临时文件");
        println!(
            "    文件存在：{}，内容 = {:?}",
            tf.path.exists(),
            fs::read_to_string(&tf.path).unwrap()
        );
        kept_path = tf.path.clone();
    }
    println!("    作用域结束后文件仍存在吗？{}", kept_path.exists());

    step(5, "标准库里的守卫：MutexGuard");
    let m = Mutex::new(0);
    {
        let mut g = m.lock().unwrap(); // MutexGuard：持锁中
        *g += 1;
        println!(
            "    持锁期间 try_lock 的结果是否失败：{}",
            m.try_lock().is_err()
        );
    } // g 在这里 drop → 自动解锁
    println!(
        "    离开作用域后 try_lock 是否成功：{}",
        m.try_lock().is_ok()
    );

    step(6, "陷阱：`let _ = guard` 立即释放");
    {
        println!("    绑定 `_g`：持锁到作用域结束");
        let _g = m.lock().unwrap();
        println!("    持锁中，try_lock 失败：{}", m.try_lock().is_err());
    }
    {
        println!("    绑定 `_`：这一行就释放");
        #[allow(let_underscore_lock)]
        // 这个 lint 默认是 deny：rustc 专门拦这个常见错误；这里为了演示才放行
        let _ = m.lock().unwrap();
        println!("    已释放，try_lock 成功：{}", m.try_lock().is_ok());
    }

    println!("\n全部完成");
}
