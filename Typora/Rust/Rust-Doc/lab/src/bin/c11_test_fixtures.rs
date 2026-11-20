//! # c11_test_fixtures：测试夹具、参数化测试、测试之间的隔离
//!
//! ```text
//! cargo run  -p lab --bin c11_test_fixtures
//! cargo test -p lab --bin c11_test_fixtures
//! cargo test -p lab --bin c11_test_fixtures -- --nocapture --test-threads=1
//! ```
//!
//! ## 观察什么
//! - `TempDir` 是个 RAII 守卫：测试结束（哪怕断言失败 panic）时 `Drop` 会删除临时目录。
//!   加 `--nocapture --test-threads=1` 能看到 `[fixture] 清理 ...` 的打印顺序。
//! - `cases!` 宏把一张表展开成一个个独立的 `#[test]`：失败时测试名直接告诉你是哪一行数据。
//! - `table_driven_loop` 是另一种写法：一个测试里循环，失败信息靠自定义消息区分。
//! - 测试默认**并行**跑在不同线程里，共享的全局状态要自己加锁（`SERIAL`）。
//!
//! ## 试着改改
//! 1. 把 `cases!` 里某一行的期望值改错，看哪一个测试名失败（其余照常通过）。
//! 2. 把 `table_driven_loop` 里某行改错，看失败信息里的自定义消息；再思考：为什么这种写法
//!    一旦第一行失败，后面的行就不会被检查了？
//! 3. 去掉 `shared_counter_*` 两个测试里的 `let _guard = SERIAL.lock()...`，用
//!    `cargo test -p lab --bin c11_test_fixtures -- --test-threads=8` 多跑几遍，
//!    观察“看似偶尔失败”的竞态（取决于调度，不一定每次复现）。
//! 4. 在 `fixture_cleans_up_on_panic` 里把 `#[should_panic]` 去掉，让它失败，确认临时目录仍被清理。

use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

// ---------------------------------------------------------------------------
// 被测代码：把若干行文本保存到文件 / 从文件读回来
// ---------------------------------------------------------------------------
fn save_lines(path: &Path, lines: &[&str]) -> std::io::Result<()> {
    fs::write(path, lines.join("\n"))
}

fn load_lines(path: &Path) -> std::io::Result<Vec<String>> {
    Ok(fs::read_to_string(path)?
        .lines()
        .map(str::to_owned)
        .collect())
}

/// 把摄氏度转成描述，用来演示参数化测试
fn describe_temp(c: i32) -> &'static str {
    match c {
        i32::MIN..=0 => "freezing",
        1..=15 => "cold",
        16..=25 => "mild",
        _ => "hot",
    }
}

// ---------------------------------------------------------------------------
// 夹具：RAII 临时目录。std 里没有 tempfile 这种东西，自己写 15 行就够教学了。
// 真实项目请用 `tempfile` crate（见 docs/ch11-testing.md 的 🛠️ 社区实践）。
// ---------------------------------------------------------------------------
static DIR_SEQ: AtomicUsize = AtomicUsize::new(0);

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(tag: &str) -> TempDir {
        // 进程号 + 递增序号：并行的测试之间不会撞目录
        let n = DIR_SEQ.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!("rust-lab-{tag}-{}-{n}", std::process::id()));
        fs::create_dir_all(&path).expect("创建临时目录失败");
        TempDir { path }
    }

    fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        // Drop 里不要 panic：删除失败就忽略
        let _ = fs::remove_dir_all(&self.path);
        println!("[fixture] 清理 {}", self.path.display());
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    println!("== 1. 用 RAII 夹具创建临时目录，写文件，读回来 ==");
    let dir = TempDir::new("demo");
    let file = dir.path().join("notes.txt");
    save_lines(&file, &["第一行", "第二行", "第三行"])?;
    println!("读回: {:?}", load_lines(&file)?);

    println!("\n== 2. 参数化的被测函数 ==");
    for c in [-5, 10, 20, 35] {
        println!("{c:>3}°C => {}", describe_temp(c));
    }

    println!("\n== 3. main 结束，dir 离开作用域，Drop 自动清理 ==");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    // ---------- 1. 夹具：setup 函数返回守卫，teardown 靠 Drop ----------
    fn setup() -> (TempDir, PathBuf) {
        let dir = TempDir::new("test");
        let file = dir.path().join("data.txt");
        save_lines(&file, &["a", "b", "c"]).unwrap();
        (dir, file) // 注意：dir 必须一并返回，否则函数一结束目录就被删了
    }

    #[test]
    fn load_reads_all_lines() {
        let (_dir, file) = setup(); // `_dir` 有名字 -> 活到函数结束；写成 `_` 会立刻 drop！
        assert_eq!(load_lines(&file).unwrap(), ["a", "b", "c"]);
    }

    #[test]
    fn load_missing_file_is_err() {
        let dir = TempDir::new("missing");
        let err = load_lines(&dir.path().join("nope.txt")).unwrap_err();
        assert_eq!(err.kind(), std::io::ErrorKind::NotFound);
    }

    // 测试断言失败（panic）时，栈展开也会运行 Drop —— 夹具照样清理
    #[test]
    #[should_panic(expected = "故意失败")]
    fn fixture_cleans_up_on_panic() {
        let _dir = TempDir::new("panic");
        panic!("故意失败");
    }

    // ---------- 2. 返回 Result 的测试：? 与 Box<dyn Error> ----------
    #[test]
    fn roundtrip() -> Result<(), Box<dyn Error>> {
        let dir = TempDir::new("roundtrip");
        let f = dir.path().join("x.txt");
        save_lines(&f, &["你好", "世界"])?;
        assert_eq!(load_lines(&f)?, ["你好", "世界"]);
        Ok(())
    }

    // ---------- 3. 参数化测试 A：循环一张表 ----------
    #[test]
    fn table_driven_loop() {
        let table = [
            (-5, "freezing"),
            (0, "freezing"),
            (1, "cold"),
            (16, "mild"),
            (26, "hot"),
        ];
        for (input, expected) in table {
            // 自定义消息里带上输入，失败时才知道是哪一行
            assert_eq!(describe_temp(input), expected, "输入 = {input}");
        }
    }

    // ---------- 4. 参数化测试 B：宏把表展开成多个独立 #[test] ----------
    macro_rules! cases {
        ($($name:ident: $input:expr => $expected:expr,)*) => {
            $(
                #[test]
                fn $name() {
                    assert_eq!(describe_temp($input), $expected);
                }
            )*
        };
    }

    cases! {
        freezing_at_zero: 0 => "freezing",
        cold_at_one: 1 => "cold",
        cold_at_fifteen: 15 => "cold",
        mild_at_sixteen: 16 => "mild",
        hot_at_forty: 40 => "hot",
    }

    // ---------- 5. 并行与共享状态 ----------
    // 全局可变状态在并行测试里是竞态来源。用一把锁把"需要独占"的测试串行化。
    static SERIAL: Mutex<()> = Mutex::new(());
    static SHARED: AtomicUsize = AtomicUsize::new(0);

    // 某个测试 panic 会让锁"中毒"(poisoned)；取回内部值继续用，别让一个失败连累其它测试
    fn serial() -> std::sync::MutexGuard<'static, ()> {
        SERIAL.lock().unwrap_or_else(|e| e.into_inner())
    }

    #[test]
    fn shared_counter_a() {
        let _guard = serial();
        SHARED.store(0, Ordering::SeqCst);
        SHARED.fetch_add(1, Ordering::SeqCst);
        std::thread::sleep(std::time::Duration::from_millis(20));
        // 没有锁的话，shared_counter_b 可能在这 20ms 里把 SHARED 改掉
        assert_eq!(SHARED.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn shared_counter_b() {
        let _guard = serial();
        SHARED.store(100, Ordering::SeqCst);
        std::thread::sleep(std::time::Duration::from_millis(20));
        assert_eq!(SHARED.load(Ordering::SeqCst), 100);
    }

    // thread_local：每个测试线程各有一份，天然隔离（测试 harness 每个测试一个线程）
    thread_local! {
        static LOCAL: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
    }

    #[test]
    fn thread_local_is_isolated() {
        LOCAL.with(|c| c.set(c.get() + 1));
        assert_eq!(LOCAL.with(|c| c.get()), 1); // 别的测试怎么改都不影响这里
    }
}
