# 第 9 章 错误处理(Error Handling)

> 对应官方：[ch09-00 Error Handling](https://doc.rust-lang.org/book/ch09-00-error-handling.html) · [ch09-01 Unrecoverable Errors with panic!](https://doc.rust-lang.org/book/ch09-01-unrecoverable-errors-with-panic.html) · [ch09-02 Recoverable Errors with Result](https://doc.rust-lang.org/book/ch09-02-recoverable-errors-with-result.html) · [ch09-03 To panic! or Not to panic!](https://doc.rust-lang.org/book/ch09-03-to-panic-or-not-to-panic.html)
>
> 配套演示：
> - `cargo run -p lab --bin c09_panic_basics`（加 `-- backtrace` 看回溯）
> - `cargo run -p lab --bin c09_result_basics`
> - `cargo run -p lab --bin c09_question_mark`
> - `cargo run -p lab --bin c09_conversions`
> - `cargo run -p lab --bin c09_custom_error`
> - `cargo run -p lab --bin c09_main_result`（加 `-- fail|custom|pretty|exitcode|exit|panic`）
> - `cargo run -p lab --bin c09_validation`
> - `cargo run -p lab --bin c09_assert_macros`（以及 `cargo test -p lab --bin c09_assert_macros`）
> - `cargo run -p lab-ext --bin e09_anyhow_thiserror`（社区的 thiserror / anyhow）
> - 综合练习：`cargo run -p lab --bin p07_log_analyzer`（日志分析器：自定义错误枚举 + `From` + `?` + `Box<dyn Error>`）
>
> 难度：入门到进阶 · 阅读时间：约 100 分钟（含跑 demo）

写 iOS / Java / Python 的人习惯用 `try / catch`。Rust **没有异常**。它把"出错"分成两类，用两套完全不同的机制处理：

- **不可恢复的错误**（程序出 bug 了）→ `panic!`，让当前线程（通常是整个程序）停下来。
- **可恢复的错误**（文件不存在、网络超时、用户输入格式不对）→ `Result<T, E>`，**作为普通的返回值**交给调用者决定。

这一章先讲两套机制本身，再把官方书没细讲、但社区天天用的东西补齐：`?` 与 `From` 的配合、`Result` / `Option` 的转换表、自定义错误类型与 `Error` trait、`Box<dyn Error>`、`thiserror` / `anyhow`、`main` 返回 `Result` 与退出码、断言宏与 `#[track_caller]`、库与应用的错误设计。

## 本章你会学到

- `panic!` 是什么、什么时候会触发、怎么看回溯（`RUST_BACKTRACE`）、**展开（unwinding）还是中止（abort）**
- `Result<T, E>`：`match`、按 `ErrorKind` 分流、`unwrap` / `expect` / `unwrap_or_else`、`let ... else`
- 错误传播：手写 `match` → `?` 运算符；`?` 能用在哪里（`Result`、`Option`、`main`）
- `?` 背后的 `From::from`：错误类型自动转换
- `Result` / `Option` 转换与组合子（`ok_or`、`map_err`、`and_then`、`transpose`、`collect::<Result<_, _>>()` ……）
- 自定义错误：`Display` + `Error` + `source()` 错误链，`Box<dyn Error + Send + Sync>`，`downcast_ref`
- `main() -> Result<(), E>` 的退出码、`ExitCode`、`process::exit`
- 什么时候该 `panic!`、什么时候该返回 `Result`；`assert!` 家族、`unreachable!` / `todo!` / `unimplemented!`、`#[track_caller]`
- 用类型做校验（newtype、`TryFrom`、`FromStr`）
- 社区实践：`thiserror`（库）、`anyhow`（应用）怎么分工
- 库 vs 应用的错误设计准则

> 🧠 对比：
> | 语言 | 机制 | 与 Rust 的差别 |
> |---|---|---|
> | Swift | `throws` / `try` / `catch`，`Result<T, E>` 也有 | Swift 的 `throws` 是语言级语法糖，错误类型默认擦除（`any Error`）；Rust 的 `Result` 是普通枚举，错误类型写在签名里（Swift 6 的 typed throws 与之接近） |
> | ObjC | `NSError **` 出参 + 返回 `BOOL/nil`；`@try/@catch` 很少用 | Rust 的 `Result` 就是"把 `NSError` 出参做成返回值"，而且编译器强制你处理 |
> | Java | checked / unchecked 异常 | Rust 全是"checked"：不处理 `Result` 编译器警告（`#[must_use]`）；`panic!` ≈ 不该捕获的 `RuntimeException` / `Error` |
> | Python / JS | 异常，`try/except` | 异常是隐式的控制流，签名里看不出；Rust 的 `Result` 显式出现在签名里 |
> | Go | `(value, err)` 多返回值 + `if err != nil` | 思路最接近；Rust 用 `?` 一个字符替代 `if err != nil { return err }`，并且 `Result` 是和值绑定的 sum type，不会"忘了检查就用了零值" |
> | C++ | 异常 / `std::expected`（C++23） | `Result` ≈ `std::expected`；Rust 无异常，因此没有"异常安全"问题 |

## 9.0 错误处理总览

Rust 要求你**预见错误、并在编译前处理它**。绝大多数可能失败的 API 都返回 `Result`，你不处理它就不能拿到里面的值，也不能默默丢掉它（丢掉会触发 `unused_must_use` 警告）。

```rust,no_run
use std::fs::File;

fn main() {
    File::open("hello.txt"); // 警告：unused `Result` that must be used
}
```

```text
warning: unused `Result` that must be used
 --> unused_result.rs:3:5
  |
3 |     File::open("hello.txt");
  |     ^^^^^^^^^^^^^^^^^^^^^^^
  |
  = note: this `Result` may be an `Err` variant, which should be handled
  = note: `#[warn(unused_must_use)]` (part of `#[warn(unused)]`) on by default
help: use `let _ = ...` to ignore the resulting value
  |
3 |     let _ = File::open("hello.txt");
  |     +++++++
```

想**明确表示"我知道会失败，我不在乎"**，写 `let _ = ...;`（编译器给的提示）。

决策流程图（先记住这个，后面每一节都是在展开它）：

```text
出错了吗？
├─ 是程序 bug / 违反了契约 / 状态已损坏 / 无法继续      → panic!（含 unwrap/expect/assert!/下标越界）
└─ 是"预料中会发生"的失败（IO、解析、网络、用户输入）  → 返回 Result<T, E>
      ├─ 调用者能做出有意义的区分和恢复                  → 自定义错误枚举（thiserror）
      └─ 调用者只会"报告并退出 / 重试整体"               → Box<dyn Error> / anyhow::Error
```

---

## 9.1 用 `panic!` 处理不可恢复的错误

有时候，糟糕的事情就是会发生，你也无能为力。这时就用 **`panic!`**。

### 9.1.1 触发 panic 的两种方式

1. **你的代码做了会导致 panic 的事**：越界访问、除以零、`unwrap` 一个 `None`、`RefCell` 重复可变借用、整数溢出（debug 构建）……
2. **你显式调用 `panic!` 宏**。

```rust,should_panic
fn main() {
    panic!("crash and burn");
}
```

```text
thread 'main' panicked at src/main.rs:2:5:
crash and burn
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

读这段输出：

- `thread 'main'`：panic 发生在哪个线程（较新的编译器，例如本机的 1.97，还会在线程名后显示线程 id：`thread 'main' (2002176) panicked at ...`；上面的示例省略了它）；
- `src/main.rs:2:5`：文件:行:列；
- 下一行是你给的消息；
- `note: ...`：提醒你可以打开回溯。

`panic!` 的参数和 `println!` 一样，支持格式化：`panic!("编号 {} 出错了", id)`。它的类型是 `!`（never type，"永不返回"），所以可以出现在任何需要某种类型的位置：

```rust,should_panic
fn main() {
    let x: i32 = if false { 1 } else { panic!("走到了不该走的分支") };
    println!("{x}");
}
```

### 9.1.2 使用 `panic!` 的回溯（backtrace）

多数时候 panic 并不是你显式写的，而是库代码或标准库里触发的，报告的位置往往在你**调用**的那一行（得益于 `#[track_caller]`，见 9.5.4）。

```rust,should_panic
fn main() {
    let v = vec![1, 2, 3];
    v[99];
}
```

```text
thread 'main' panicked at src/main.rs:4:6:
index out of bounds: the len is 3 but the index is 99
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

设置环境变量 `RUST_BACKTRACE=1` 再运行，会打印**调用栈**。`c09_panic_basics` 带了一个专门的演示（`inner_a` 调 `inner_b`，`inner_b` 里越界访问）：

```bash
RUST_BACKTRACE=1 cargo run -p lab --bin c09_panic_basics -- backtrace
```

实测输出（节选；路径在你的机器上会不同）：

```text
thread 'main' (1887277) panicked at lab/src/bin/c09_panic_basics.rs:76:14:
index out of bounds: the len is 3 but the index is 99
stack backtrace:
   0: __rustc::rust_begin_unwind
   1: core::panicking::panic_fmt
   2: core::panicking::panic_bounds_check
   3: <usize as core::slice::index::SliceIndex<[i32]>>::index
   4: <[i32] as core::ops::index::Index<usize>>::index
   5: <alloc::vec::Vec<i32> as core::ops::index::Index<usize>>::index
   6: c09_panic_basics::inner_b
             at ./lab/src/bin/c09_panic_basics.rs:76:14
   7: c09_panic_basics::inner_a
             at ./lab/src/bin/c09_panic_basics.rs:70:5
   8: <c09_panic_basics::inner_a as core::ops::function::FnOnce<()>>::call_once
   ...
  13: c09_panic_basics::main
```

**怎么读回溯**：从上往下是"最近调用 → 最早调用"。0~5 是标准库里的帧，**往下找第一个出现你自己代码的帧**（这里是 `6: c09_panic_basics::inner_b`，带 `at 文件:行:列`），那就是问题的起点；再往下的 `inner_a`、`main` 是它的调用者。

| 设置 | 效果 |
|---|---|
| `RUST_BACKTRACE=1` | 打印精简回溯（过滤掉大部分运行时内部帧） |
| `RUST_BACKTRACE=full` | 打印完整回溯，包含运行时与展开机制的内部帧 |
| `RUST_LIB_BACKTRACE=0` | 只关掉库（如 `anyhow`）捕获的回溯，不影响 panic 回溯 |
| 不设置 | 只提示一句 `note: run with ...` |

要看到带"文件:行号"的回溯，需要**调试符号**。`cargo run`（debug 构建）默认有；`--release` 构建通常没有，除非在 `Cargo.toml` 里 `[profile.release] debug = true`（或 `debug = "line-tables-only"`）。

> 💡 小知识：回溯是 panic 发生的**那一刻**捕获的，所以即使 panic 被 `catch_unwind` 接住，你在自定义 panic hook 里仍可以用 `std::backtrace::Backtrace::force_capture()` 取得它（见 [x05-debugging-and-performance.md](x05-debugging-and-performance.md)）。

### 9.1.3 展开（unwinding）还是中止（abort）

panic 发生时有两种善后方式：

- **展开（unwind，默认）**：从 panic 发生处沿调用栈**往回走**，逐层清理——**依次 drop 每个栈帧里的局部变量**（所以文件会被关闭、锁会被释放、`Drop` 里的日志会输出）。
- **中止（abort）**：什么都不清理，**立刻终止进程**，让操作系统回收内存。

`c09_panic_basics` 的步骤 3 把展开过程打印了出来：

```rust
struct Guard(&'static str);

impl Drop for Guard {
    fn drop(&mut self) {
        println!("Guard({}) 被 drop", self.0);
    }
}

fn level2() {
    let _g = Guard("level2");
    panic!("在 level2 炸了");
}

fn level1() {
    let _g = Guard("level1");
    level2();
    println!("这行不会执行");
}

fn main() {
    let result = std::panic::catch_unwind(level1);
    println!("接住了吗？is_err = {}", result.is_err());
}
```

```text
Guard(level2) 被 drop
Guard(level1) 被 drop
接住了吗？is_err = true
```

（stderr 里还会有一行 panic 消息，这里省略。）

展开需要额外的"清理表"，会让二进制变大一些。如果你更在意**体积**，并且不需要清理，可以在 `Cargo.toml` 里切换到中止：

```toml
[profile.release]
panic = "abort"
```

| | `panic = "unwind"`（默认） | `panic = "abort"` |
|---|---|---|
| panic 时 | 逐层 drop 局部变量，线程结束 | 立即终止进程（SIGABRT，退出码通常是 134） |
| `catch_unwind` | 可以接住 | **不起作用** |
| 线程 panic 是否影响其他线程 | 只有该线程结束（`join()` 返回 `Err`） | 整个进程被杀 |
| 二进制体积 | 稍大 | 更小 |
| 适合 | 服务器、需要隔离故障的程序、测试 | 嵌入式、体积敏感的 CLI、不允许"半死不活" |

> ⚠️ 坑：
> - 测试需要展开才能接住 `#[should_panic]` 的 panic。Cargo 在 `cargo test` / `cargo bench` 时会**忽略** `panic = "abort"`（测试框架固定使用展开），所以你在 `[profile.release]` 里设置它不会影响测试。
> - 如果你的库里有 `Drop` 负责重要清理（写日志、解锁、回滚事务），要意识到使用者可能开了 `panic = "abort"`，这些 `Drop` 就**不会运行**。重要的持久化清理不要只靠 `Drop`。

> 🧠 对比：Java / Python 的异常传播就相当于"展开 + finally"。C++ 的栈展开（stack unwinding）和 Rust 的几乎一样（也有 `-fno-exceptions` 对应 `panic=abort`）。Go 的 `panic` 默认也展开并执行 `defer`，用 `recover()` 接住；Rust 的 `catch_unwind` 对应 `recover`，但**极少用**（见 9.1.5）。

### 9.1.4 panic 的常见来源与退出码

`c09_panic_basics` 步骤 1、2 把常见来源跑了一遍。下表的消息全部是实测的（debug 构建）：

| 触发 | panic 消息 |
|---|---|
| `panic!("...")` | 你写的消息 |
| `None.unwrap()` | ``called `Option::unwrap()` on a `None` value`` |
| `Err(e).unwrap()` | ``called `Result::unwrap()` on an `Err` value: ParseIntError { kind: InvalidDigit }`` |
| `Err(e).expect("msg")` | `msg: ParseIntError { kind: InvalidDigit }` |
| `Ok(v).unwrap_err()` | ``called `Result::unwrap_err()` on an `Ok` value: 1`` |
| `v[99]`（`len = 3`） | `index out of bounds: the len is 3 but the index is 99` |
| `&v[2..1]` | `slice index starts at 2 but ends at 1` |
| `&v[..5]`（`len = 1`） | `range end index 5 out of range for slice of length 1` |
| `v.remove(10)` | `removal index (is 10) should be < len (is 3)` |
| `1 / 0`（整数） | `attempt to divide by zero` |
| `1 % 0` | `attempt to calculate the remainder with a divisor of zero` |
| `i32::MAX + 1`（debug） | `attempt to add with overflow` |
| `0u32 - 1`（debug） | `attempt to subtract with overflow` |
| `i32::MIN.abs()`（debug） | `attempt to negate with overflow` |
| `1i32 << 40`（debug） | `attempt to shift left with overflow` |
| `RefCell` 已借用时再 `borrow_mut` | `RefCell already borrowed` |
| `&"你好"[0..1]` | `end byte index 1 is not a char boundary; it is inside '你' (bytes 0..3 of string)` |
| `HashMap` 的 `map["x"]`（键不存在） | `no entry found for key` |
| `u8::try_from(300).unwrap()` | ``called `Result::unwrap()` on an `Err` value: TryFromIntError(PosOverflow)`` |
| `unreachable!("...")` | `internal error: entered unreachable code: ...` |
| `todo!()` | `not yet implemented` |
| `unimplemented!("原因")` | `not implemented: 原因` |

**panic 的退出码**：panic 导致主线程结束时，进程退出码是 **101**（见 `c09_main_result -- panic`）；子线程 panic 只会让该线程结束，不改变进程退出码。

#### 整数溢出：debug panic，release 回绕

```rust
fn main() {
    let a: u8 = std::hint::black_box(255);
    println!("{}", a.wrapping_add(1)); // 0       —— 回绕（取模）
    println!("{:?}", a.checked_add(1)); // None    —— 溢出返回 None
    println!("{}", a.saturating_add(1)); // 255     —— 饱和（卡在边界）
    println!("{:?}", a.overflowing_add(1)); // (0, true) —— 结果 + 是否溢出
}
```

`a + 1` 在 **debug 构建里 panic**（`attempt to add with overflow`），在 **release 构建里默认静默回绕**（`overflow-checks` 默认关闭）。想让 release 也检查，写在 `Cargo.toml`：

```toml
[profile.release]
overflow-checks = true
```

如果溢出是编译期就能确定的（如 `255u8 + 1`），编译器直接报错（deny 级的 `arithmetic_overflow` lint），根本跑不到运行时。所以 demo 里用 `black_box` 骗过编译器。

> 🛠️ 社区实践：做**金额、长度、下标计算**时，业务上不能容忍静默回绕，就显式选择语义：`checked_*`（失败返回 `None`，再转成你的错误）、`saturating_*`、或者干脆在 release 开启 `overflow-checks`。

### 9.1.5 接住 panic：`catch_unwind`（很少用）

```rust
use std::panic;

fn main() {
    let r = panic::catch_unwind(|| {
        let v: Vec<u32> = Vec::new();
        v.iter().sum::<u32>() / v.len() as u32 // 0 / 0 → panic
    });
    println!("is_err = {}", r.is_err()); // true
    if let Err(payload) = r {
        // payload 是 Box<dyn Any + Send>，通常是 &str 或 String
        if let Some(s) = payload.downcast_ref::<&str>() {
            println!("消息: {s}"); // attempt to divide by zero
        }
    }
}
```

`catch_unwind` **不是 try/catch**。它存在是为了处理少数几个特殊场景：

- **FFI 边界**：展开穿过 C 栈是未定义行为，Rust 函数导出给 C 调用时必须在边界处接住；
- **线程池 / 服务器**：不让一个任务的 panic 带崩整个进程（`std::thread::spawn` 内部已经做了，`join()` 返回 `Err`；`tokio` 的 `spawn` 也一样）；
- **测试框架**（`#[test]` 就是靠它）。

注意事项：

- 闭包需要满足 `UnwindSafe`（意思是"panic 之后里面的状态即使被改了一半，也不会被别人观察到不一致"）。捕获了 `&mut` 的闭包通常不满足，需要 `AssertUnwindSafe(...)` 包一层——这等于你**向编译器保证**状态没被弄坏；
- `panic = "abort"` 时它**完全不工作**；
- 不要拿它做业务上的错误处理——那是 `Result` 的工作。

子线程 panic 不会拖垮主线程（`c09_panic_basics` 步骤 4）：

```rust
use std::thread;

fn main() {
    let h = thread::spawn(|| {
        panic!("子线程出错");
    });
    match h.join() {
        Ok(()) => println!("子线程正常结束"),
        Err(payload) => {
            println!("join 得到 Err：{:?}", payload.downcast_ref::<&str>()); // Some("子线程出错")
        }
    }
    println!("主线程继续运行");
}
```

### 9.1.6 自定义 panic 的"报告方式"：panic hook

`std::panic::set_hook` 可以替换默认的 panic 输出。`c09_*` 的 demo 大量使用它，让输出变成一行：

```rust
use std::panic;

fn main() {
    panic::set_hook(Box::new(|info| {
        let loc = info.location().map(|l| format!("{}:{}", l.file(), l.line()));
        println!("[钩子] 消息={:?} 位置={:?}", info.payload_as_str(), loc);
    }));

    let _ = panic::catch_unwind(|| {
        let x: Option<i32> = std::hint::black_box(None);
        x.unwrap();
    });
}
```

```text
[钩子] 消息=Some("called `Option::unwrap()` on a `None` value") 位置=Some("src/main.rs:10:11")
```

> 🛠️ 社区实践：生产服务里常在启动时 `set_hook`，把 panic 信息、回溯、线程名发给日志系统 / Sentry，**然后调用原来的 hook**（`let prev = panic::take_hook();`）。`color-eyre`、`human-panic` 这些 crate 提供了更友好的现成 hook。`tracing` 项目里一般用 `tracing_panic` 一类小库把 panic 变成 `error!` 日志。

### 9.1.7 `panic_any` 与 `resume_unwind`（极少）

`panic::panic_any(任意值)` 可以用任意类型当 payload（`c09_panic_basics` 步骤 6）；`panic::resume_unwind(payload)` 能把接住的 panic **原样重新抛出**而**不触发 panic hook**（用于线程池把子任务的 panic 转给调用者）。普通业务代码里用不到。

> ⚠️ 坑：
> - 在 `Drop` 实现里 panic，如果此时已经在展开中（"双重 panic"），进程会**直接 abort**。`Drop` 里不要 panic。
> - 持有 `Mutex` 锁时 panic，锁会变成 **poisoned**（中毒），后续 `lock()` 返回 `Err`。第 16 章会讲。
> - `main` 线程 panic → 进程退出（码 101）；其他线程 panic → 只有该线程结束。

> 🔍 想不起名字时：想"崩溃并打印位置" → `panic!`；"调试时断言" → `assert!` / `debug_assert!`；"表示这里不应该走到" → `unreachable!`；"先占个位以后再写" → `todo!`；"故意不支持" → `unimplemented!`；"接住 panic" → `std::panic::catch_unwind`；"换 panic 输出" → `std::panic::set_hook`；"体积小一点/不展开" → `panic = "abort"`；"看调用栈" → `RUST_BACKTRACE=1`。


---

## 9.2 用 `Result` 处理可恢复的错误

> 配套演示：`c09_result_basics`、`c09_question_mark`

大多数错误没严重到要让程序停下来。打开文件失败——可能只是文件不存在，你想创建它；用户输入了 `abc` 而你要的是数字——提示重新输入即可。这些情况用 **`Result`**：

```text
enum Result<T, E> {
    Ok(T),   // 成功，带着结果
    Err(E),  // 失败，带着错误
}
```

`T` 是成功时的值的类型，`E` 是失败时错误的类型。`Ok` / `Err` 在 prelude 里，不需要写 `Result::Ok`。

```rust,no_run
use std::fs::File;

fn main() {
    // File::open 的返回类型是 Result<File, std::io::Error>
    let greeting_file_result = File::open("hello.txt");
    println!("{greeting_file_result:?}");
}
```

如果文件不存在，打印的是 `Err(Os { code: 2, kind: NotFound, message: "No such file or directory" })`。

> 🔍 想不起名字时：Rust 没有 `try-catch`，对应的是返回 `Result` + `match` / `?`。"错误码"→ `Result`；"可选值"→ `Option`；"异常"→ 不存在（不可恢复的叫 `panic!`）。

### 9.2.1 `match` 处理 `Result`

```rust,no_run
use std::fs::File;

fn main() {
    let greeting_file_result = File::open("hello.txt");

    let greeting_file = match greeting_file_result {
        Ok(file) => file,
        Err(error) => panic!("Problem opening the file: {error:?}"),
    };
    let _ = greeting_file;
}
```

`Ok` 时取出里面的 `file`；`Err` 时 panic。这是最原始的写法，下面几节逐步让它更好看。

### 9.2.2 匹配不同的错误（Matching on Different Errors）

打开失败有很多种原因：不存在、没权限、是目录……`io::Error` 有一个 `kind()` 方法返回 `io::ErrorKind`，可以按种类分流：不存在就创建，其他的 panic。

```rust,no_run
use std::fs::File;
use std::io::ErrorKind;

fn main() {
    let greeting_file_result = File::open("hello.txt");

    let greeting_file = match greeting_file_result {
        Ok(file) => file,
        Err(error) => match error.kind() {
            ErrorKind::NotFound => match File::create("hello.txt") {
                Ok(fc) => fc,
                Err(e) => panic!("Problem creating the file: {e:?}"),
            },
            _ => panic!("Problem opening the file: {error:?}"),
        },
    };
    let _ = greeting_file;
}
```

这里的 `_ =>` 兜底分支是必需的：`ErrorKind` 被标记为 `#[non_exhaustive]`，标准库以后可能新增变体。`c09_result_basics` 步骤 2 在系统临时目录里跑通了这个例子（不污染你的项目目录）。

同样的套路适用于 `ParseIntError`：

```rust
use std::num::IntErrorKind::*;

fn main() {
    for s in ["42", "", "x1", "300", "-300"] {
        match s.parse::<i8>() {
            Ok(n) => println!("{s:?} => 成功 {n}"),
            Err(e) => {
                let hint = match e.kind() {
                    Empty => "空字符串",
                    InvalidDigit => "含非法字符",
                    PosOverflow => "太大了（超过 i8::MAX）",
                    NegOverflow => "太小了（低于 i8::MIN）",
                    _ => "其他（IntErrorKind 是 non_exhaustive）",
                };
                println!("{s:?} => 失败：{hint}");
            }
        }
    }
}
```

```text
"42" => 成功 42
"" => 失败：空字符串
"x1" => 失败：含非法字符
"300" => 失败：太大了（超过 i8::MAX）
"-300" => 失败：太小了（低于 i8::MIN）
```

#### 用 `Result` 的方法替代 `match`（Alternatives to Using `match` with `Result<T, E>`）

嵌套 `match` 太啰嗦。`Result` 有很多方法，配合**闭包**能让代码变平。书里用 `unwrap_or_else`：

```rust,no_run
use std::fs::File;
use std::io::ErrorKind;

fn main() {
    let greeting_file = File::open("hello.txt").unwrap_or_else(|error| {
        if error.kind() == ErrorKind::NotFound {
            File::create("hello.txt").unwrap_or_else(|error| {
                panic!("Problem creating the file: {error:?}");
            })
        } else {
            panic!("Problem opening the file: {error:?}");
        }
    });
    let _ = greeting_file;
}
```

行为与上面完全一样，没有嵌套的 `match`。第 13 章学了闭包和迭代器后，你会发现更多这样的"组合子"写法。

### 9.2.3 出错就 panic 的快捷方式：`unwrap` 与 `expect`

**`unwrap`**：`Ok(v)` 返回 `v`，`Err(e)` 直接 panic。

```rust,no_run
use std::fs::File;

fn main() {
    let greeting_file = File::open("hello.txt").unwrap();
    let _ = greeting_file;
}
```

文件不存在时：

```text
thread 'main' panicked at src/main.rs:4:49:
called `Result::unwrap()` on an `Err` value: Os { code: 2, kind: NotFound, message: "No such file or directory" }
```

**`expect`**：和 `unwrap` 一样，但让你**自己写 panic 消息**：

```rust,no_run
use std::fs::File;

fn main() {
    let greeting_file = File::open("hello.txt")
        .expect("hello.txt should be included in this project");
    let _ = greeting_file;
}
```

```text
thread 'main' panicked at src/main.rs:5:10:
hello.txt should be included in this project: Os { code: 2, kind: NotFound, message: "No such file or directory" }
```

> 🛠️ 社区实践：**`expect` 消息怎么写？** 约定是**陈述你相信的不变量**（"为什么我认为这里不会失败"），而不是复述错误本身：
>
> | 好 | 差 |
> |---|---|
> | `.expect("配置文件由 build.rs 生成，必定存在")` | `.expect("failed to open file")`（错误本身已经说了） |
> | `.expect("HOME 环境变量在 macOS/Linux 下总是存在")` | `.expect("error")` |
> | `.expect("regex 是编译期常量，必定合法")` | `.unwrap()`（出问题时找不到原因） |
>
> 生产代码里 `expect` 比 `unwrap` 更容易排查（消息里有人写的理由，也方便 `grep`）。很多团队用 clippy 的 `unwrap_used` / `expect_used` lint 来管制二者在非测试代码里的出现。

`unwrap` / `expect` 家族还有不会 panic 的兄弟：

| 方法 | 出错时 |
|---|---|
| `unwrap()` / `expect("msg")` | **panic** |
| `unwrap_or(默认值)` | 返回默认值（参数**提前求值**） |
| `unwrap_or_else(\|e\| ...)` | 调用闭包得到值（惰性；闭包拿到错误 `e`） |
| `unwrap_or_default()` | 返回 `T::default()`（`0` / `""` / `vec![]`） |
| `unwrap_err()` / `expect_err("msg")` | 反过来：`Ok` 时 panic；常用于测试 |
| `ok()` / `err()` | 转成 `Option`，丢弃另一侧 |

```rust
fn main() {
    let bad = "abc".parse::<i32>();
    let good = "5".parse::<i32>();
    println!("{} {}", bad.clone().unwrap_or(0), good.clone().unwrap_or(0)); // 0 5
    println!("{}", bad.clone().unwrap_or_else(|e| e.to_string().len() as i32)); // 29
    println!("{}", bad.clone().unwrap_or_default()); // 0
    println!("{:?} {:?}", bad.clone().ok(), good.ok()); // None Some(5)
    println!("{}", bad.unwrap_err()); // invalid digit found in string
}
```

### 9.2.4 `let ... else`：失败就提前退出

`let ... else`（Rust 1.65+）是处理"拿不到就提前返回"最顺手的写法：成功时变量绑定在**外层作用域**，失败时执行 `else` 块，而 `else` 块必须**发散**（`return` / `break` / `continue` / `panic!`）。

```rust
fn parse_pair(s: &str) -> Option<(i32, i32)> {
    let Some((a, b)) = s.split_once(',') else {
        println!("{s:?}: 缺少逗号");
        return None;
    };
    let Ok(a) = a.trim().parse::<i32>() else {
        println!("{s:?}: 左边不是整数");
        return None;
    };
    let Ok(b) = b.trim().parse::<i32>() else {
        println!("{s:?}: 右边不是整数");
        return None;
    };
    Some((a, b)) // a、b 在 let else 之外依然可用 —— 这是它比 if let 好的地方
}

fn main() {
    for s in ["1, 2", "12", "x,2", "1,y"] {
        println!("{s:?} => {:?}", parse_pair(s));
    }
}
```

```text
"12": 缺少逗号
"x,2": 左边不是整数
"1,y": 右边不是整数
```

（先打印的是各个失败提示，`println!("{s:?} => ...")` 在 `parse_pair` 返回后才执行，所以真实输出里提示与结果交错出现，运行 `c09_result_basics` 步骤 6 可以看到。）

`else` 块不发散会编译失败：

```rust,compile_fail,E0308
fn main() {
    let Ok(n) = "x".parse::<i32>() else {
        println!("bad");
    }; // else 块的类型是 ()，但必须是 !
    println!("{n}");
}
```

```text
error[E0308]: `else` clause of `let...else` does not diverge
  |
2 |       let Ok(n) = "x".parse::<i32>() else {
  |  _________________________________________^
3 | |         println!("bad");
4 | |     };
  | |_____^ expected `!`, found `()`
  |
  = help: try adding a diverging expression, such as `return` or `panic!(..)`
  = help: ...or use `match` instead of `let...else`
```

也常配合 `if let` / `matches!` / `is_ok_and` 使用：

```rust
use std::io;

fn main() {
    let r: Result<u32, io::Error> = Ok(7);
    if let Ok(n) = &r {
        println!("{n}"); // 7
    }
    println!("{}", r.as_ref().is_ok_and(|n| *n > 5)); // true
    println!("{}", matches!(r, Ok(n) if n % 2 == 1)); // true
}
```

### 9.2.5 传播错误（Propagating Errors）

函数里调用了可能失败的操作，不想在这里处理，想**把错误交给调用者**——这叫**传播**。写法：函数返回 `Result`，出错时 `return Err(...)`。

书里的例子：从文件读用户名。

```rust
use std::fs::File;
use std::io::{self, Read};

fn read_username_from_file() -> Result<String, io::Error> {
    let username_file_result = File::open("hello.txt");

    let mut username_file = match username_file_result {
        Ok(file) => file,
        Err(e) => return Err(e), // 出错就早返回给调用者
    };

    let mut username = String::new();

    match username_file.read_to_string(&mut username) {
        Ok(_) => Ok(username),
        Err(e) => Err(e),
    }
}

fn main() {
    match read_username_from_file() {
        Ok(name) => println!("{name}"),
        Err(e) => println!("读取失败：{} ({:?})", e, e.kind()),
    }
}
```

调用者拿到 `Result` 后，可以决定：panic？重试？给用户提示？这就是"把决定权交给调用者"。

### 9.2.6 `?` 运算符

上面样板代码太多——每一步都是 `match { Ok(x) => x, Err(e) => return Err(e) }`。Rust 提供了**问号运算符 `?`** 来替代这个模式：

```rust
use std::fs::File;
use std::io::{self, Read};

fn read_username_from_file() -> Result<String, io::Error> {
    let mut username_file = File::open("hello.txt")?;
    let mut username = String::new();
    username_file.read_to_string(&mut username)?;
    Ok(username)
}

fn main() {
    println!("{:?}", read_username_from_file().map_err(|e| e.kind()));
}
```

`expr?` 的含义：

- `expr` 是 `Ok(v)` → 整个表达式的值是 `v`，继续往下执行；
- `expr` 是 `Err(e)` → **从当前函数 `return Err(From::from(e))`**。

最关键的是 `From::from(e)` 这一步：**`?` 会自动做错误类型转换**（见 9.2.7）。

还可以链式调用：

```rust
use std::fs::File;
use std::io::{self, Read};

fn read_username_from_file() -> Result<String, io::Error> {
    let mut username = String::new();
    File::open("hello.txt")?.read_to_string(&mut username)?;
    Ok(username)
}

fn main() {
    let _ = read_username_from_file();
}
```

终极版——标准库直接提供了 `fs::read_to_string`：

```rust
use std::fs;
use std::io;

fn read_username_from_file() -> Result<String, io::Error> {
    fs::read_to_string("hello.txt")
}

fn main() {
    let _ = read_username_from_file();
}
```

`c09_question_mark` 步骤 1 把这 4 个版本并排跑了一遍，结果一致。

> 🧠 对比：`?` 在 Swift 里是 `try`（不过 Swift 的 `try` 是写在调用前面，`?` 写在后面）；在 Go 里省掉的是 `if err != nil { return err }`；在 Kotlin 里类似 `getOrElse { return it }`；在 C++ 里类似提案中的 `TRY` 宏 / `std::expected` 的 `and_then`。

> 💡 小知识：`?` 是语法糖，展开大致等价于：
>
> ```text
> match expr {
>     Ok(v) => v,
>     Err(e) => return Err(From::from(e)),
> }
> ```
>
> 更准确地说，它基于标准库的 `Try` / `FromResidual` trait（还未完全稳定），所以 `Result`、`Option`、`Poll`、`ControlFlow` 都能用 `?`。你自己的类型暂时不能实现它。

### 9.2.7 `?` 与 `From`：错误类型自动转换

`?` 返回的错误是 `From::from(e)`，所以：**只要函数返回的错误类型 `E2` 实现了 `From<E1>`，`?` 就可以把 `E1` 自动转成 `E2`**。

```rust
use std::fmt;
use std::fs;
use std::io;
use std::num::ParseIntError;

#[derive(Debug)]
enum AppError {
    Io(io::Error),
    Parse(ParseIntError),
    Negative(i64),
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AppError::Io(e) => write!(f, "I/O 错误: {e}"),
            AppError::Parse(e) => write!(f, "解析错误: {e}"),
            AppError::Negative(n) => write!(f, "不允许负数: {n}"),
        }
    }
}
impl std::error::Error for AppError {}

// 有了这两个 From，`?` 就能把 io::Error 和 ParseIntError 自动转成 AppError
impl From<io::Error> for AppError {
    fn from(e: io::Error) -> Self {
        AppError::Io(e)
    }
}
impl From<ParseIntError> for AppError {
    fn from(e: ParseIntError) -> Self {
        AppError::Parse(e)
    }
}

fn read_positive(path: &str) -> Result<i64, AppError> {
    let text = fs::read_to_string(path)?; // io::Error -> AppError::Io
    let n: i64 = text.trim().parse()?; // ParseIntError -> AppError::Parse
    if n < 0 {
        return Err(AppError::Negative(n)); // 自己的错误直接构造
    }
    Ok(n)
}

fn main() {
    println!("{}", read_positive("/no/such/file").unwrap_err());
}
```

`c09_question_mark` 步骤 3 实测输出：

```text
pos.txt   => Ok(7)
neg.txt   => Err(不允许负数: -3)   (Debug: Negative(-3))
text.txt  => Err(解析错误: invalid digit found in string)   (Debug: Parse(ParseIntError { kind: InvalidDigit }))
ghost.txt => Err(I/O 错误: No such file or directory (os error 2))   (Debug: Io(Os { code: 2, kind: NotFound, message: "No such file or directory" }))
```

没有对应的 `From` 实现，`?` 就会报错：

```rust,compile_fail,E0277
#[derive(Debug)]
struct MyErr;

fn f(s: &str) -> Result<i32, MyErr> {
    let x = s.parse::<i32>()?;
    Ok(x)
}
```

```text
error[E0277]: `?` couldn't convert the error to `MyErr`
 --> q_no_from2.rs:4:29
  |
3 | fn f(s: &str) -> Result<i32, MyErr> {
  |                  ------------------ expected `MyErr` because of this
4 |     let x = s.parse::<i32>()?;
  |               --------------^ the trait `From<ParseIntError>` is not implemented for `MyErr`
  |               |
  |               this can't be annotated with `?` because it has type `Result<_, ParseIntError>`
  |
note: `MyErr` needs to implement `From<ParseIntError>`
  = note: the question mark operation (`?`) implicitly performs a conversion on the error value using the `From` trait
```

> ⚠️ 坑：如果写成 `let x: i32 = s.parse()?;`（不写 turbofish，靠类型标注推断），编译器会先把 `parse` 的错误类型推成 `MyErr`，然后报一个**更难读的 E0271**（`type mismatch resolving <i32 as FromStr>::Err == MyErr`）。这时请把 `parse::<i32>()` 写明，错误信息立刻变清楚。

**两种常见做法**：

1. **自己的错误枚举 + 手写（或 `thiserror` 生成）`From`**：库代码常用，调用者能 `match`（见 9.4）；
2. **`Box<dyn Error>`**：一个类型装下所有错误，应用代码常用（见 9.2.9）。

### 9.2.8 `?` 可以用在哪里（Where to Use the `?` Operator）

**`?` 只能用在返回类型兼容的函数里**——也就是返回 `Result`、`Option`（或其他实现了 `FromResidual` 的类型）的函数。在返回 `()` 的 `main` 里用会报错：

```rust,compile_fail,E0277
fn main() {
    let n: i32 = "5".parse()?;
    println!("{n}");
}
```

```text
error[E0277]: the `?` operator can only be used in a function that returns `Result` or `Option` (or another type that implements `FromResidual`)
 --> q_in_main.rs:2:29
  |
1 | fn main() {
  | --------- this function should return `Result` or `Option` to accept `?`
2 |     let n: i32 = "5".parse()?;
  |                             ^ cannot use the `?` operator in a function that returns `()`
  |
help: consider adding return type
  |
1 ~ fn main() -> Result<(), Box<dyn std::error::Error>> {
```

两个解决办法：

1. 把函数改成返回 `Result`（或 `Option`）；
2. 用 `match` / `unwrap_or_else` 等就地处理。

#### `?` 用在 `Option` 上

`?` 对 `Option` 的行为：`Some(v)` → 取出 `v`；`None` → 提前 `return None`。

```rust
fn last_char_of_first_line(text: &str) -> Option<char> {
    text.lines().next()?.chars().last()
}

fn main() {
    println!("{:?}", last_char_of_first_line("Hello, world\nHow are you today?")); // Some('d')
    println!("{:?}", last_char_of_first_line("")); // None（没有第一行）
    println!("{:?}", last_char_of_first_line("\nhi")); // None（第一行是空的，没有最后一个字符）
}
```

多级 `Option` 取值，一串 `?` 比嵌套 `if let` 清爽：

```rust
struct Config {
    db: Option<Db>,
}
struct Db {
    port: Option<u16>,
}

fn port_of(c: &Config) -> Option<u16> {
    let db = c.db.as_ref()?;
    let port = db.port?;
    Some(port)
}

fn main() {
    let c1 = Config { db: Some(Db { port: Some(5432) }) };
    let c2 = Config { db: Some(Db { port: None }) };
    let c3 = Config { db: None };
    println!("{:?} {:?} {:?}", port_of(&c1), port_of(&c2), port_of(&c3)); // Some(5432) None None
}
```

#### `Result` 与 `Option` 不能直接混用 `?`

`?` 不会自动把 `Option` 当作 `Result`（也不会反过来）：

```rust,compile_fail,E0277
fn f(v: &[i32]) -> Result<i32, String> {
    let x = v.first()?; // first() 返回 Option，但函数返回 Result
    Ok(*x)
}
```

```text
error[E0277]: the `?` operator can only be used on `Result`s, not `Option`s, in a function that returns `Result`
 --> q_option_in_result.rs:2:22
  |
2 |     let x = v.first()?;
  |                      ^ use `.ok_or(...)?` to provide an error compatible with `Result<i32, String>`
```

```rust,compile_fail,E0277
fn f(s: &str) -> Option<i32> {
    let x: i32 = s.parse()?; // parse 返回 Result，但函数返回 Option
    Some(x)
}
```

```text
error[E0277]: the `?` operator can only be used on `Option`s, not `Result`s, in a function that returns `Option`
 --> q_result_in_option.rs:2:27
  |
2 |     let x: i32 = s.parse()?;
  |                           ^ use `.ok()?` if you want to discard the `Result<Infallible, _>` error information
```

用 `ok_or` / `ok_or_else` / `ok()` 显式转换：

```rust
fn parse_opt(s: &str) -> Option<i32> {
    let n = s.parse::<i32>().ok()?; // Result -> Option，丢弃错误细节
    Some(n * 2)
}

fn first_even(v: &[i32]) -> Result<i32, String> {
    let x = v.iter().find(|x| *x % 2 == 0).ok_or("没有偶数")?; // Option -> Result，补上错误；&str 经 From 转成 String
    Ok(*x)
}

fn main() {
    println!("{:?} {:?}", parse_opt("21"), parse_opt("x")); // Some(42) None
    println!("{:?} {:?}", first_even(&[1, 3, 4]), first_even(&[1, 3])); // Ok(4) Err("没有偶数")
}
```

#### `main` 也可以返回 `Result`

`main` 的返回类型不一定是 `()`：它可以是任何实现了 `std::process::Termination` 的类型，最常见的是 `Result<(), E>`（`E: Debug`）。

```rust,no_run
use std::error::Error;
use std::fs::File;

fn main() -> Result<(), Box<dyn Error>> {
    let greeting_file = File::open("hello.txt")?;
    let _ = greeting_file;
    Ok(())
}
```

`Box<dyn Error>` 的意思是"任何实现了 `Error` trait 的类型"（见 9.2.9）。因此 `main` 里可以放心用 `?` 处理各种不同类型的错误。

`main` 返回 `Err(e)` 时：

- 进程退出码是 **1**（`ExitCode::FAILURE`）；返回 `Ok(())` 时是 **0**；
- 向 **stderr** 打印 **`Error: {e:?}`**——注意是 **Debug** 格式，不是 `Display`。

`c09_main_result` 把各种退出方式都跑一遍。实测：

| 命令 | stderr / stdout | 退出码 |
|---|---|---|
| `c09_main_result`（默认） | 正常 | **0** |
| `-- fail`（`"abc".parse::<i32>()?`） | `Error: ParseIntError { kind: InvalidDigit }` | **1** |
| `-- custom`（自定义错误 `Plain { code: 7 }`） | `Error: Plain { code: 7 }`（Debug！） | **1** |
| `-- pretty`（手写 `Debug`） | `Error: 配置文件 app.toml 第 3 行缺少 `[server]`` | **1** |
| `-- exitcode`（返回 `ExitCode::from(42)`） | 正常 | **42** |
| `-- exit`（`process::exit(3)`） | 正常，但**不运行 `Drop`** | **3** |
| `-- panic` | `thread 'main' panicked at ...` | **101** |

```rust,no_run
use std::process::ExitCode;

fn main() -> ExitCode {
    // ExitCode::SUCCESS = 0；ExitCode::FAILURE = 1；ExitCode::from(n: u8) = n
    if std::env::args().count() > 5 {
        return ExitCode::from(2); // 例如约定"2 = 参数错误"
    }
    ExitCode::SUCCESS
}
```

`main` 还可以返回 `Result<ExitCode, E>`（`c09_main_result` 就是这么写的）：成功时自己决定退出码，失败时走 `Error: ...` 路径。

> ⚠️ 坑：`main` 返回 `Err` 时打印的是 `Debug` 而非 `Display`。如果你的错误类型 `#[derive(Debug)]`，用户会看到 `Error: Plain { code: 7 }` 这样"程序员味"的输出。两种办法：
> 1. 手写 `Debug`，让它输出人话（`c09_main_result -- pretty` 的做法）；
> 2. 不在 `main` 里直接返回，改成 `fn main() -> ExitCode { match run() { Ok(()) => SUCCESS, Err(e) => { eprintln!("错误: {e}"); FAILURE } } }`，自己决定怎么打印（`p07_log_analyzer` 就是这么写的，还顺便沿 `source()` 打印了整条错误链）。
>
> `anyhow::Result` 作为 `main` 返回类型时，`anyhow::Error` 的 `Debug` 格式会漂亮地打印 `Caused by:` 链（见 9.6）。

#### `process::exit` 与 `main` 返回的区别

`std::process::exit(code)` 会**立刻终止进程**：**不会展开栈，也不会运行当前栈上变量的 `Drop`**（`-- exit` 模式里看不到 `drop main 里的守卫`）。所以：

- 优先从 `main` 返回（`ExitCode` / `Result`），让 `Drop` 正常运行（缓冲区刷新、文件关闭、锁释放）；
- 只有在深层代码里确实要立即退出（例如 CLI 参数错误），才用 `process::exit`，并确保之前该刷新的东西刷新过了（`stdout().flush()`）。

#### 在不返回 `Result` 的地方想用 `?`

稳定版 Rust 没有 `try { }` 块。要在局部用 `?`，可以用**立即调用的闭包**：

```rust
use std::num::ParseIntError;

fn main() {
    let result: Result<i32, ParseIntError> = (|| {
        let a: i32 = "10".parse()?;
        let b: i32 = "20".parse()?;
        Ok(a + b)
    })();
    println!("{result:?}"); // Ok(30)
}
```

注意：闭包里的 `?` 让**闭包**返回 `Err`，不是外层函数。

### 9.2.9 `Box<dyn Error>` 与 `Error` trait

#### `std::error::Error` trait

标准库的 `Error` trait 定义大致是：

```text
pub trait Error: Debug + Display {
    fn source(&self) -> Option<&(dyn Error + 'static)> { None }   // 引起这个错误的"下一层"原因
    // description() / cause() 已弃用，不要实现或调用
}
```

要成为合格的错误类型，需要：`Debug`（通常派生）、`Display`（给人看的一句话）、`impl Error for T {}`（空的 impl 就够，只有有"下一层原因"时才覆盖 `source`）。

`Display` 的约定：**只描述这一层**，不要把 `source` 的消息拼进来，否则打印整条链时会重复。

#### `Box<dyn Error>`：一个类型装下所有错误

`dyn Error` 是 trait 对象，`Box<dyn Error>` 是"装在堆上的、任意实现了 `Error` 的值"。有了 `From` 的魔法，`?` 能把几乎所有错误转成它：

```rust
use std::error::Error;
use std::fs;

fn first_line_number(path: &str) -> Result<i32, Box<dyn Error>> {
    let text = fs::read_to_string(path)?; // io::Error -> Box<dyn Error>
    let line = text.lines().next().ok_or("文件是空的")?; // &str -> Box<dyn Error>
    let n = line.trim().parse::<i32>()?; // ParseIntError -> Box<dyn Error>
    Ok(n)
}

fn main() {
    println!("{}", first_line_number("/no/such").unwrap_err());
}
```

`c09_question_mark` 步骤 2 实测：

```text
num.txt    => Ok(42)
bad.txt    => Err(invalid digit found in string)
empty.txt  => Err(文件是空的)
ghost.txt  => Err(No such file or directory (os error 2))
```

`&str` 和 `String` 也能直接变成 `Box<dyn Error>`：

```rust
use std::error::Error;

fn demo(kind: u8) -> Result<(), Box<dyn Error>> {
    match kind {
        0 => Err("字面量也能变成错误")?,
        1 => Err(format!("格式化出来的错误 #{kind}"))?,
        _ => Ok(()),
    }
}

fn main() {
    println!("{:?}", demo(0).map_err(|e| e.to_string())); // Err("字面量也能变成错误")
    println!("{:?}", demo(1).map_err(|e| e.to_string())); // Err("格式化出来的错误 #1")
    println!("{:?}", demo(2).map_err(|e| e.to_string())); // Ok(())
}
```

#### `Box<dyn Error + Send + Sync>`

需要把错误**跨线程传递**（`thread::spawn` 的返回值、`tokio::spawn`、放进 channel）时，要求错误是 `Send + Sync`，写成 `Box<dyn Error + Send + Sync>`（常简写为类型别名）：

```rust
use std::error::Error;

type BoxError = Box<dyn Error + Send + Sync + 'static>;

fn needs_send() -> Result<(), BoxError> {
    let _n: i32 = "x".parse()?; // ParseIntError: Send + Sync，可以转
    Ok(())
}

fn main() {
    println!("{:?}", needs_send().map_err(|e| e.to_string())); // Err("invalid digit found in string")
}
```

错误里如果含有 `Rc<..>` 或裸指针（不是 `Send`），就转不进去：

```rust,compile_fail,E0277
use std::error::Error;
use std::fmt;
use std::rc::Rc;

#[derive(Debug)]
struct E(Rc<i32>);
impl fmt::Display for E {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "e")
    }
}
impl Error for E {}

fn f() -> Result<(), Box<dyn Error + Send + Sync>> {
    Err(E(Rc::new(1)))? // Rc 不是 Send
}
```

> 🛠️ 社区实践：`Box<dyn Error + Send + Sync>` 是应用层的"万能错误类型"。`anyhow::Error` 就是它的增强版（带上下文、回溯、`downcast`）。**库不应该对外暴露 `Box<dyn Error>`**（调用者无法 `match` 具体错误，也不能 `impl From<YourError> for ...`——因为 `Box<dyn Error>` 自己没实现 `Error`），应该暴露具体的错误枚举。

#### 找回具体类型：`downcast_ref`

```rust
use std::error::Error;
use std::fmt;

#[derive(Debug)]
struct Negative(i64);
impl fmt::Display for Negative {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "不允许负数: {}", self.0)
    }
}
impl Error for Negative {}

fn main() {
    let boxed: Box<dyn Error> = Box::new(Negative(-9));
    if let Some(Negative(n)) = boxed.downcast_ref::<Negative>() {
        println!("取回具体错误：Negative({n})"); // Negative(-9)
    }
}
```

`downcast_ref::<T>()`（借用）、`downcast::<T>()`（拿走所有权，失败时把原 Box 还给你）、`is::<T>()`（只判断）。这相当于 Java 里的 `instanceof` + 强转；用得越少越好——能 `match` 具体枚举就不要 downcast。

### 9.2.10 错误链：`source()`

一个错误往往由更底层的错误引起："读取配置失败"是因为"文件不存在"，"文件不存在"是因为操作系统返回 `ENOENT`。`Error::source()` 把它们串成一条**链**：

```rust
use std::error::Error;
use std::fmt;
use std::io;

#[derive(Debug)]
struct ConfigError {
    path: String,
    source: io::Error,
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "读取配置 {} 失败", self.path) // 只描述这一层
    }
}

impl Error for ConfigError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(&self.source) // 返回底层原因
    }
}

/// 沿 source() 链打印：anyhow 的 `{:#}` / `{:?}` 输出的原理
fn report(e: &dyn Error) -> String {
    let mut out = format!("错误: {e}");
    let mut cur = e.source();
    while let Some(inner) = cur {
        out.push_str(&format!("\n  └─ 原因: {inner}"));
        cur = inner.source();
    }
    out
}

fn main() {
    let err = std::fs::read_to_string("/no/such.conf").map_err(|source| ConfigError {
        path: "/no/such.conf".to_string(),
        source,
    });
    println!("{}", report(&err.unwrap_err()));
}
```

```text
错误: 读取配置 /no/such.conf 失败
  └─ 原因: No such file or directory (os error 2)
```

这就是 `c09_custom_error` 的核心。该 demo 里还有三层的链：`ConfigError::Field → FieldError::Int → ParseIntError`，实测：

```text
错误: 第 1 行字段 `port` 无效
  └─ 原因: 不是合法整数
    └─ 原因: invalid digit found in string
```

> 💡 小知识：给错误**加上下文**是错误处理里价值最大的事之一。单纯 `?` 往上抛，最后用户看到的是 `No such file or directory (os error 2)`——哪个文件？为什么要读？而 `map_err(|source| ConfigError { path, source })` 加上"在读哪个文件"之后，错误立刻变得可操作。`anyhow` 的 `.context("...")` 就是把这件事做成一个方法。

### 9.2.11 `Result` 在测试里

测试函数可以返回 `Result<(), E>`（`E: Debug`）：函数体里直接用 `?`，返回 `Err` 就等于测试失败。

```rust,no_run
#[cfg(test)]
mod tests {
    use std::num::ParseIntError;

    #[test]
    fn parses_with_question_mark() -> Result<(), ParseIntError> {
        let n: i32 = "42".parse()?;
        assert_eq!(n, 42);
        Ok(())
    }

    #[test]
    fn boxed_dyn_error_is_fine_too() -> Result<(), Box<dyn std::error::Error>> {
        let n: u8 = "7".parse()?;
        let f: f64 = "2.5".parse()?;
        assert!((f * f64::from(n) - 17.5).abs() < 1e-9);
        Ok(())
    }
}
```

注意：返回 `Result` 的测试**不能**同时用 `#[should_panic]`；想断言"确实是 `Err`"用 `assert!(matches!(..))` 或 `.unwrap_err()`。这些测试在 `c09_assert_macros.rs` 末尾，可以用 `cargo test -p lab --bin c09_assert_macros` 运行（实测 4 个测试通过）。


---

## 9.3 要不要 `panic!`（To `panic!` or Not to `panic!`）

> 配套演示：`c09_validation`、`c09_assert_macros`

既然两套机制都有，怎么选？

- 你**直接 `panic!`** 就等于替调用者做了决定："这个情况**无法恢复**"。调用者再也没机会处理。
- 你**返回 `Result`** 就把决定权**交给调用者**：他可以 panic，也可以恢复。

所以默认选择：**不确定时，返回 `Result`**。但也有些情况 `panic!`（或 `unwrap` / `expect`）更合适。

### 9.3.1 示例、原型代码和测试

写**示例代码**、**快速原型**和**测试**时，`unwrap` / `expect` 是合适的：

- 示例里满屏的错误处理会盖住你想讲的重点；
- 原型阶段你还不知道最终的错误处理策略，`unwrap` 是个**显眼的占位符**，以后可以全局搜索替换；
- 测试里，出错就应该让测试失败，`unwrap` 恰好做到了这一点。

```rust
#[test]
fn parse_works() {
    let n: i32 = "42".parse().unwrap(); // 测试里用 unwrap 很正常
    assert_eq!(n, 42);
}

fn main() {}
```

> 🛠️ 社区实践：原型阶段还有两个更明确的占位宏——`todo!()`（"还没写"）与 `unimplemented!()`（"故意不支持"）。它们类型是 `!`，能通过编译，运行到才 panic（见 9.5.3）。

### 9.3.2 你比编译器知道得更多

有时你**逻辑上**确定 `Result` 一定是 `Ok`，但编译器看不出来。这时 `unwrap` / `expect` 是合理的。**在 `expect` 里写下你为什么这么认为：**

```rust
use std::net::IpAddr;

fn main() {
    let home: IpAddr = "127.0.0.1"
        .parse()
        .expect("Hardcoded IP address should be valid");
    println!("{home}");
}
```

`"127.0.0.1"` 是字面量，一定合法，但 `parse` 返回 `Result`，编译器不知道。如果以后这个字符串改成来自用户输入，**就必须改成处理 `Result`**。

另一种常见情形：刚检查过 `is_empty()` 再 `expect("刚检查过非空")`。更好的写法是直接 `let Some(x) = v.iter().max() else { return };`——不用二次判断。

> ⚠️ 坑：不要用 `unwrap` 去"处理"**来自外部的数据**（用户输入、文件内容、网络响应）。外部数据出错是预期内的。

### 9.3.3 错误处理指导原则（Guidelines for Error Handling）

官方书的原则：在以下情况建议 `panic!`：

- **坏状态（bad state）**：某个**假设、保证、契约或不变量被破坏**——例如无效的值、矛盾的值、缺失的值被传进了你的代码——**并且**满足以下至少一条：
  - 这种坏状态不是"预期内偶尔发生"的（比如用户输入格式错了就是预期内的）；
  - 之后的代码依赖"不处于这个坏状态"，如果继续跑会出更大的问题；
  - 你没法用你的类型把这个"状态"编码进去（9.3.4 会讲怎么**尽量**编码）。
- 调用者传了**无意义的值**给你，你无法处理，且这是调用者的 bug：`panic!`，并在文档里写出 `# Panics` 一节（标准库就这么做，如 `Vec::insert`）。
- 调用了**不受你控制的外部代码**，它返回了一个你无法修复的非法状态：`panic!` 往往比继续运行要好。

在以下情况应当返回 `Result`：

- **失败是预期内的**：解析器收到了畸形输入、HTTP 请求返回了限流状态——这些**不是 bug**，调用者需要知道并处理。

总结成一张表：

| 场景 | 选择 | 为什么 |
|---|---|---|
| 下标越界、除以零、`RefCell` 重复借用 | `panic!`（语言自带） | 程序 bug |
| 函数的前置条件被调用者破坏（如 `Guess::new(200)`） | `panic!` + 文档里写 `# Panics` | 契约违反，是调用者的 bug |
| 内部不变量被破坏（`unreachable!`、`assert!`） | `panic!` | 状态已损坏，继续跑更糟 |
| 用户输入 / 文件 / 网络 / 外部进程的结果 | `Result` | 预期内会失败 |
| 库的公共 API 中可能失败的操作 | `Result`（并用具体错误类型） | 调用者要能处理 |
| 示例 / 原型 / 测试 | `unwrap` / `expect` / `todo!` | 简洁，且显眼 |
| 你"确定"不会失败（字面量解析、刚检查过） | `expect("陈述为什么")` | 把假设写进代码 |

库作者的额外原则：**库不要 panic 于"环境问题"**（文件不存在、网络断开）；只在**调用者违反 API 契约**时 panic。库里的 panic 会让使用者的整个应用崩掉，而且他们没法在边界之外补救。

### 9.3.4 用自定义类型做校验（Custom Types for Validation）

猜数字游戏里，用户输入的数字必须在 1 到 100 之间。每个用到它的地方都检查一遍很啰嗦，还容易漏。更好的办法：**创建一个专用的类型，让"合法性"变成类型的一部分**：

```rust
pub struct Guess {
    value: i32, // 私有字段！外部只能通过 new 构造
}

impl Guess {
    pub fn new(value: i32) -> Guess {
        if value < 1 || value > 100 {
            panic!("Guess value must be between 1 and 100, got {value}.");
        }
        Guess { value }
    }

    pub fn value(&self) -> i32 {
        self.value // getter：因为字段私有，必须提供读取方法
    }
}

fn main() {
    let g = Guess::new(42);
    println!("{}", g.value());
}
```

要点：

- **字段私有**：外部代码不能绕过 `new` 直接构造 `Guess { value: 1000 }`。**只要拿到一个 `Guess`，它就一定合法**。
- 接收 `Guess` 的函数不需要再检查范围——类型本身就是证明。
- 超出范围时 `new` panic：调用者传了违反契约的值，是调用者的 bug（要在文档里写 `# Panics`）。

如果值来自**外部输入**（预期会出错），就不该 panic，要返回 `Result`：

```rust
mod guess {
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct Guess {
        value: i32,
    }

    impl Guess {
        /// 违反契约就 panic —— 适合"调用者肯定传对"的内部代码
        ///
        /// # Panics
        /// `value` 不在 1..=100 时 panic。
        pub fn new(value: i32) -> Guess {
            if !(1..=100).contains(&value) {
                panic!("Guess value must be between 1 and 100, got {value}.");
            }
            Guess { value }
        }

        /// 不想 panic 的版本：适合处理外部输入
        pub fn try_new(value: i32) -> Result<Guess, String> {
            if (1..=100).contains(&value) {
                Ok(Guess { value })
            } else {
                Err(format!("{value} 不在 1..=100 之内"))
            }
        }

        pub fn value(&self) -> i32 {
            self.value
        }
    }
}

fn main() {
    println!("{:?}", guess::Guess::try_new(0)); // Err("0 不在 1..=100 之内")
    println!("{:?}", guess::Guess::try_new(100)); // Ok(Guess { value: 100 })
    println!("{}", guess::Guess::new(42).value());
}
```

字段私有是靠**模块边界**保证的：同一个模块里的代码仍可直接写 `Guess { value: 1000 }`，所以要把类型放进 `mod`（或单独的文件 / crate）。从外面直接构造会得到 **E0451**：

```rust,compile_fail,E0451
mod guess {
    pub struct Guess {
        value: i32,
    }
    impl Guess {
        pub fn new(v: i32) -> Guess {
            Guess { value: v }
        }
    }
}

fn main() {
    let g = guess::Guess { value: 1000 };
}
```

```text
error[E0451]: field `value` of struct `Guess` is private
```

#### 更地道的写法：`TryFrom` 与 `FromStr`

标准库为"可能失败的转换"提供了两个 trait，用它们比自己起名字（`try_new`）更容易被工具链和读者识别：

- **`TryFrom<T>`**（`try_from` / `try_into`）：值 → 值，如 `u32 → Port`；
- **`FromStr`**（`str::parse::<T>()`）：字符串 → 值，如 `"a@b.com" → Email`。

```rust
use std::fmt;
use std::str::FromStr;

// ---------- newtype + TryFrom：端口号 ----------
#[derive(Debug, Clone, Copy, PartialEq)]
struct Port(u16);

#[derive(Debug, PartialEq)]
enum PortError {
    Zero,
    TooBig(u32),
}

impl fmt::Display for PortError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PortError::Zero => write!(f, "端口不能是 0"),
            PortError::TooBig(n) => write!(f, "端口 {n} 超过 65535"),
        }
    }
}
impl std::error::Error for PortError {}

impl TryFrom<u32> for Port {
    type Error = PortError;
    fn try_from(n: u32) -> Result<Self, Self::Error> {
        match n {
            0 => Err(PortError::Zero),
            1..=65535 => Ok(Port(n as u16)),
            _ => Err(PortError::TooBig(n)),
        }
    }
}

// ---------- newtype + FromStr：邮箱（只做最小检查） ----------
#[derive(Debug, PartialEq)]
struct Email(String);

#[derive(Debug, PartialEq)]
enum EmailError {
    MissingAt,
    EmptyPart,
}

impl FromStr for Email {
    type Err = EmailError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (user, domain) = s.split_once('@').ok_or(EmailError::MissingAt)?;
        if user.is_empty() || domain.is_empty() {
            return Err(EmailError::EmptyPart);
        }
        Ok(Email(s.to_ascii_lowercase()))
    }
}

/// 参数类型是 Email：这个函数里不需要、也不应该再校验一次
fn send_welcome(to: &Email) -> String {
    format!("已向 {} 发送欢迎邮件", to.0)
}

fn main() {
    for n in [8080_u32, 0, 70000] {
        match Port::try_from(n) {
            Ok(p) => println!("{n} => 合法 {p:?}"),
            Err(e) => println!("{n} => 非法：{e}"),
        }
    }
    let p: Result<Port, _> = 443_u32.try_into(); // 实现了 TryFrom 就自动有 try_into
    println!("{p:?}");

    for s in ["Ann@Example.com", "no-at-sign", "@nouser.com", "user@"] {
        match s.parse::<Email>() {
            Ok(e) => println!("{s:<16} => Ok，{}", send_welcome(&e)),
            Err(e) => println!("{s:<16} => Err({e:?})"),
        }
    }
}
```

`c09_validation` 的实测输出：

```text
8080 => 合法 Port(8080)
0 => 非法:端口不能是 0
70000 => 非法:端口 70000 超过 65535
443.try_into() = Ok(Port(443))
Ann@Example.com  => Ok,已向 ann@example.com 发送欢迎邮件
no-at-sign       => Err(MissingAt)
@nouser.com      => Err(EmptyPart)
user@            => Err(EmptyPart)
```

标准库自己的数值转换也是同样的思路。**窄化转换用 `try_from`，不要用 `as`**：

```rust
fn main() {
    println!("{:?}", u8::try_from(300_i32)); // Err(TryFromIntError(PosOverflow))
    println!("{}", 300_i32 as u8); // 44 —— as 会静默截断！
}
```

> 🛠️ 社区实践：这个套路叫 **"解析而不是校验"（Parse, don't validate）**：在系统边界（读配置、读请求）**一次性**把原始数据（`String` / `i32`）解析成带含义的类型（`Email` / `Port`），之后内部函数只接受解析后的类型，再也不用重复检查。`url::Url`、`uuid::Uuid`、`std::net::IpAddr`、`std::num::NonZeroU32`、`chrono::NaiveDate` 都是这个思路。想让类型更严格的 crate：`nutype`、`garde`、`validator`。

> 🧠 对比：Swift 里相当于 `struct Email { private let value: String; init?(_ s: String) }`（failable initializer）。ObjC 里常见的是"工厂方法返回 nil + `NSError **`"，类型上没有任何保证。

### 9.3.5 小结

Rust 的错误处理特性帮你写出**更健壮**的代码：

- `panic!` 表示"程序处于它无法处理的状态，让它停下来"；
- `Result` 表示"操作可能失败，调用者应该决定怎么办"；
- 这两种方式都写在**类型和签名**里，所以读代码的人和编译器都能看见；
- 用自定义类型把"合法性"编码进类型，减少需要 `panic!` 的地方。

---

## 9.4 自定义错误类型与库 / 应用的错误设计

> 配套演示：`cargo run -p lab --bin c09_custom_error`、`cargo run -p lab --bin p07_log_analyzer`

### 9.4.1 错误类型的两种常见形状

**形状 1：枚举**——每个变体是一种失败原因，调用者能 `match`。库最常用。

```rust
use std::fmt;
use std::io;
use std::num::ParseIntError;

#[derive(Debug)]
pub enum ConfigError {
    /// 带上下文：哪个文件，加上底层的 io::Error
    Io { path: String, source: io::Error },
    /// 语法错误：第几行，原文是什么
    Syntax { line: usize, text: String },
    /// 字段值无效：哪一行、哪个键、底层的解析错误
    Field { line: usize, key: String, source: ParseIntError },
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConfigError::Io { path, .. } => write!(f, "读取配置 {path} 失败"),
            ConfigError::Syntax { line, text } => write!(f, "第 {line} 行语法错误: {text:?}"),
            ConfigError::Field { line, key, .. } => write!(f, "第 {line} 行字段 `{key}` 无效"),
        }
    }
}

impl std::error::Error for ConfigError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            ConfigError::Io { source, .. } => Some(source),
            ConfigError::Syntax { .. } => None,
            ConfigError::Field { source, .. } => Some(source),
        }
    }
}

fn main() {
    let e = ConfigError::Syntax { line: 3, text: "oops".into() };
    println!("{e}");
}
```

**形状 2：不透明的结构体**——只暴露 `kind()` 或几个查询方法，隐藏内部细节，以后加变体不算破坏性变更。标准库的 `std::io::Error` 就是这个形状（`kind()` 返回 `ErrorKind`）。

```rust
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive] // 以后加变体不会破坏下游的 match
pub enum ErrorKind {
    NotFound,
    BadFormat,
}

#[derive(Debug)]
pub struct MyError {
    kind: ErrorKind,
    message: String, // 私有，可以随便改内部结构
}

impl MyError {
    pub fn new(kind: ErrorKind, message: impl Into<String>) -> Self {
        MyError { kind, message: message.into() }
    }
    pub fn kind(&self) -> ErrorKind {
        self.kind
    }
}

impl fmt::Display for MyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}: {}", self.kind, self.message)
    }
}
impl std::error::Error for MyError {}

fn main() {
    let e = MyError::new(ErrorKind::NotFound, "no such user");
    println!("{e} / {:?}", e.kind());
}
```

> 💡 小知识：给**公开的**错误枚举加 `#[non_exhaustive]`，以后新增变体就不算破坏性变更；代价是下游的 `match` 必须写 `_ =>`。

### 9.4.2 给错误"加上下文"

`c09_custom_error` 展示了一个关键技巧：用 `map_err` 在往上传的同时**包一层上下文**：

```rust
use std::fmt;
use std::fs;
use std::io;

#[derive(Debug)]
struct ReadError {
    path: String,
    source: io::Error,
}

impl fmt::Display for ReadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "读取 {} 失败", self.path)
    }
}
impl std::error::Error for ReadError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.source)
    }
}

fn load(path: &str) -> Result<String, ReadError> {
    fs::read_to_string(path).map_err(|source| ReadError { path: path.to_string(), source })
}

fn main() {
    println!("{}", load("/no/such").unwrap_err());
}
```

这一套"定义结构体 + Display + Error + From/map_err"手写起来样板很多——所以社区有了 `thiserror`（生成这些样板）与 `anyhow`（`.context()` 一行加上下文），见 9.6。

### 9.4.3 库 vs 应用：错误设计准则

| | **库（library）** | **应用（application / 可执行程序）** |
|---|---|---|
| 调用者是谁 | 别的程序员，要写 `match` 区别处理 | 最终用户 / 运维，只要"一条能看懂的报告" |
| 错误类型 | **具体的枚举 / 结构体**（`thiserror`） | `Box<dyn Error>` 或 **`anyhow::Error`** |
| 是否暴露底层依赖的错误类型 | 谨慎：作为变体里的 `source` 可以，但不要让公共 API 的类型签名绑死依赖版本 | 无所谓 |
| 是否加上下文 | 在变体里携带（路径、行号） | `.context("...")` |
| 是否 panic | 只在**调用者违反契约**时（并写 `# Panics`） | 顶层 `main` 里统一处理 |
| 向外部报告 | 实现 `Display` + `Error` + `source` | `main` 里打印整条链、设置退出码 |

经验法则：

1. **库用 `thiserror`，应用用 `anyhow`。** 不是对立关系——同一个项目里，库 crate 返回具体错误，二进制 crate 把它们统统 `?` 成 `anyhow::Error`。
2. **一个库一个顶层错误类型**（`pub enum Error`），公共函数返回 `Result<T, Error>`；在 crate 里写个 `pub type Result<T> = std::result::Result<T, Error>;`（标准库的 `io::Result` 就是这么来的）。
3. **不要让错误类型过细**。每个函数一个错误类型会让调用者写很多 `From`；按**模块或功能域**分一两个即可。
4. **能让调用者"做不同的事"才值得成为单独的变体**。如果调用者的处理永远是"打印并退出"，一个 `Other(String)` 就够了。
5. **`Display` 只描述这一层、不要以句号结尾、不要大写开头**（`"failed to read config"`）：因为链式打印时会被拼成 `a: b: c`。（本书的中文 demo 为了可读性没严格遵守，英文库请遵守。）
6. **`source()` 要实现**：把底层原因暴露出来，别在 `Display` 里重复它。
7. 错误类型应是 `Send + Sync + 'static`（不含 `Rc` / 裸指针），这样能放进 `Box<dyn Error + Send + Sync>`、能跨线程、能被 `anyhow` 接收。`c09_custom_error` 步骤 4 用 `assert_send_sync::<ConfigError>()` 在编译期验证了这点。

---

## 9.5 断言与占位宏、`#[track_caller]`

> 配套演示：`cargo run -p lab --bin c09_assert_macros`（以及 `cargo test -p lab --bin c09_assert_macros`）

### 9.5.1 `assert!` / `assert_eq!` / `assert_ne!`

断言用来表达**"这里必须成立，否则就是 bug"**。失败即 panic。`debug` 和 `release` 构建里**都会检查**。

```rust
fn main() {
    let a = 2 + 2;
    assert!(a == 4);
    assert_eq!(a, 4);
    assert_ne!(a, 5);
    assert!(a == 4, "a 应该是 4，实际是 {a}"); // 可以带自定义消息（和 println! 同样的格式化）
    assert_eq!(a, 4, "加法坏了？a={a}");
}
```

失败时的输出（`c09_assert_macros` 步骤 1 实测）：

```text
a 应该是 5,实际是 4 @ lab/src/bin/c09_assert_macros.rs:54            ← assert!(a == 5, "...")
assertion `left == right` failed
  left: 4
 right: 5                                                            ← assert_eq!(a, 5)
assertion `left == right` failed: 加法坏了?a=4
  left: 4
 right: 5                                                            ← assert_eq!(a, 5, "...")
assertion `left != right` failed
  left: 4
 right: 4                                                            ← assert_ne!(a, 4)
```

`assert_eq!` 失败时会打印**左右两个值**，所以要求两边都实现 `PartialEq + Debug`。

> ⚠️ 坑：**浮点数不要用 `assert_eq!`**：`0.1 + 0.2` 不等于 `0.3`（实测左边是 `0.30000000000000004`）。写成 `assert!((a - b).abs() < 1e-9)`，或用 `approx` 之类的 crate。

`matches!` 让断言可以写模式：`assert!(matches!(v, Some(n) if n > 2))`。

### 9.5.2 `debug_assert!`：只在 debug 构建里检查

`debug_assert!` / `debug_assert_eq!` / `debug_assert_ne!` 在 **release 构建里整个被删掉**——括号里的表达式也**不会被求值**。适合"检查昂贵、但调试时很有价值"的不变量：

```rust
fn binary_search_first(v: &[i32], x: i32) -> Option<usize> {
    debug_assert!(v.is_sorted(), "binary_search 的前提是有序"); // release 里零开销
    v.binary_search(&x).ok()
}

fn main() {
    println!("{:?}", binary_search_first(&[1, 2, 3], 2)); // Some(1)
}
```

> ⚠️ 坑：**断言里不要放有副作用的代码**。`debug_assert!({ counter += 1; true })` 在 debug 里 `counter` 自增，在 release 里不自增——行为不同。`c09_assert_macros` 步骤 2 演示了这点：debug 下 `counter = 1`，`--release` 下为 `0`。
>
> `cfg!(debug_assertions)` 能在运行时/编译期查询当前是否开启了 debug 断言。

### 9.5.3 `unreachable!` / `todo!` / `unimplemented!`

三个宏的类型都是 `!`，所以可以放在任何需要某种类型的位置（如 `match` 的分支）：

| 宏 | 语气 | panic 消息 |
|---|---|---|
| `todo!()` | "还没写，稍后补" | `not yet implemented` |
| `unimplemented!("原因")` | "故意不支持（至少现在不）" | `not implemented: 原因` |
| `unreachable!("原因")` | "逻辑上不可能到达；到达了就是 bug" | `internal error: entered unreachable code: 原因` |

```rust
enum Op {
    Add,
    Sub,
    Mul,
}

fn apply(op: Op, a: i32, b: i32) -> i32 {
    match op {
        Op::Add => a + b,
        Op::Sub => a - b,
        Op::Mul => todo!(), // 编译通过，运行到才 panic
    }
}

fn main() {
    println!("{}", apply(Op::Add, 1, 2)); // 3
    println!("{}", apply(Op::Sub, 1, 2)); // -1
    let _ = Op::Mul;
}
```

`unreachable!` 的典型用法：你已经用其他方式排除了某些情况，但编译器不知道：

```rust
fn parity(n: u32) -> &'static str {
    match n % 2 {
        0 => "偶数",
        1 => "奇数",
        _ => unreachable!("n % 2 只可能是 0 或 1"),
    }
}

fn main() {
    println!("{}", parity(7)); // 奇数
}
```

> 🔍 想不起名字时：`unreachable_unchecked` 是 `unsafe` 的"告诉优化器这里绝不会到"，到达即未定义行为，极少使用；日常用安全的 `unreachable!`。

### 9.5.4 `#[track_caller]`：让 panic 报告"调用者"的位置

函数里 `panic!`，位置默认是 panic 所在那一行。但如果这个函数是个"工具函数"（比如你自己写的 `check_positive`），你更想知道**是谁调用它时传错了值**。给函数加 `#[track_caller]`，panic 的位置就指向**调用处**：

```rust
use std::panic::{self, Location};

#[track_caller]
fn check_positive(n: i32) -> i32 {
    if n <= 0 {
        panic!("需要正数,得到 {n}");
    }
    n
}

fn check_positive_plain(n: i32) -> i32 {
    if n <= 0 {
        panic!("需要正数,得到 {n}");
    }
    n
}

#[track_caller]
fn whereami() -> &'static Location<'static> {
    Location::caller() // 主动取"调用者"位置：用于日志、自定义错误
}

fn main() {
    panic::set_hook(Box::new(|info| {
        let loc = info.location().unwrap();
        println!("panic 位置: 第 {} 行", loc.line());
    }));
    let _ = panic::catch_unwind(|| check_positive(-1)); // 位置 = 这一行（调用处）
    let _ = panic::catch_unwind(|| check_positive_plain(-1)); // 位置 = 函数内部
    println!("whereami 在第 {} 行被调用", whereami().line());
}
```

`c09_assert_macros` 步骤 4 实测：带 `#[track_caller]` 的版本位置是 `...:166`（`try_it` 里调用它的那一行），不带的是 `...:151`（函数内部）。

标准库的 `unwrap`、`expect`、数组下标、`RefCell::borrow_mut` 等都带 `#[track_caller]`，这就是为什么你在 panic 消息里看到的是**自己的代码行**，而不是标准库内部。

> 🛠️ 社区实践：自己写会 panic 的工具函数（断言辅助、`expect` 变体）时，加 `#[track_caller]` 是礼貌；它对性能影响极小（多传一个隐藏参数）。限制：不能用在 `extern "C"` 函数上、也不能用在 trait 的某些位置（有例外，见 Reference）。

---

## 9.6 社区实践：`thiserror` 与 `anyhow`

> 配套演示：`cargo run -p lab-ext --bin e09_anyhow_thiserror`
> 对照阅读：`cargo run -p lab --bin c09_custom_error`（纯 std 手写的同类实现）

手写错误类型的样板（`Display`、`Error`、`From`、`source`）很机械。两个 crate 把它们消化掉了，它们**分工不同**：

| | `thiserror` | `anyhow` |
|---|---|---|
| 解决什么 | 用 derive 宏**生成**错误类型的样板代码 | 提供一个**万能错误类型** `anyhow::Error` + `.context()` |
| 保留具体类型吗 | **保留**（你自己的枚举） | **擦除**（装进一个 Box），需要时 `downcast_ref` |
| 谁用 | **库**（调用者要 `match`） | **应用**（只需要报告） |
| 运行时开销 | 无（只是生成代码） | 一次堆分配；可选捕获回溯 |

两者经常**同时出现**：库用 `thiserror` 定义具体错误，应用用 `anyhow` 汇总。

### 9.6.1 `thiserror`（库）

```toml
# Cargo.toml
[dependencies]
thiserror = "2"
```

```rust,ignore
use thiserror::Error;

#[derive(Debug, Error)]
pub enum DataError {
    /// `#[source]`：这个字段是"原因"，会出现在 source() 里；`{path}` 引用字段做格式化
    #[error("读取 {path} 失败")]
    Io {
        path: String,
        #[source]
        source: io::Error,
    },

    /// `#[from]`：自动生成 `impl From<ParseIntError> for DataError`，同时它也是 source
    #[error("不是合法整数")]
    Parse(#[from] ParseIntError),

    /// 元组变体用 `{0}` 引用第 0 个字段
    #[error("值 {0} 超出范围 1..=100")]
    Range(i64),

    /// 没有 source 的普通变体
    #[error("缺少键 {key}")]
    Missing { key: &'static str },
}

/// 库函数：返回具体的错误类型，调用者可以 match
pub fn parse_score(text: &str) -> Result<i64, DataError> {
    let n: i64 = text.trim().parse()?; // ParseIntError → DataError::Parse（自动 From）
    if !(1..=100).contains(&n) {
        return Err(DataError::Range(n));
    }
    Ok(n)
}
```

对照 9.2.7 手写的 `AppError`：`#[error("...")]` 生成 `Display`；`#[from]` 同时生成 `From` 和 `source()`；`#[source]` 只标记 `source`；`#[error(transparent)]` 让 `Display` 和 `source` 直接转发给内部错误。

上面这些代码在 `lab-ext/src/bin/e09_anyhow_thiserror.rs` 里**完整编译并运行**过。该 demo 步骤 1 的输出：

```text
"88" => Ok(88)
"eighty" => 解析失败,底层: invalid digit found in string
"500" => 越界 500
Display      : 读取 /no/such/file 失败
Debug        : Io { path: "/no/such/file", source: Os { code: 2, kind: NotFound, message: "No such file or directory" } }
source().is_some() = true
Missing 变体 : 缺少键 name
```

去掉 `#[from]` 再用 `?`，会得到 **E0277**（`?` couldn't convert the error to `DataError`）。

### 9.6.2 `anyhow`（应用）

```toml
[dependencies]
anyhow = "1"
```

```rust,ignore
use anyhow::{Context, Result, anyhow, bail, ensure};

/// 应用层函数：返回 anyhow::Result<T>（= Result<T, anyhow::Error>），随手 `?`，随手 `.context`
fn load_average(paths: &[&str]) -> Result<f64> {
    ensure!(!paths.is_empty(), "至少要给一个文件"); // 条件不成立就 return Err(anyhow!(...))
    let mut sum = 0;
    for p in paths {
        // with_context：闭包只在出错时才执行（惰性），适合要 format! 的场景
        let n = read_score_file(p).with_context(|| format!("处理成绩文件 {p} 时出错"))?;
        sum += n;
    }
    Ok(sum as f64 / paths.len() as f64)
}

fn check(n: i32) -> Result<i32> {
    ensure!(n >= 0, "n 不能为负,收到 {n}");
    if n > 1000 {
        bail!("n 太大了: {n}"); // = return Err(anyhow!(...))
    }
    if n == 13 {
        return Err(anyhow!("不吉利的数字 {}", n));
    }
    Ok(n)
}

fn main() -> Result<()> {
    // Option 也能 .context：把 None 变成错误
    let first = [0_u8; 0].first().copied().context("数组是空的");
    // ...
    load_average(&["a.txt", "b.txt"])?; // main 返回 anyhow::Result：失败时打印错误链并以码 1 退出
    Ok(())
}
```

`anyhow` 最有用的是**错误链的三种打印格式**。实测（`e09_anyhow_thiserror` 步骤 2，其中的文件名是临时目录里的 `bad.txt`）：

```text
{}   只有最外层 : 处理成绩文件 bad.txt 时出错
{:#} 一行链     : 处理成绩文件 bad.txt 时出错: 不是合法整数: invalid digit found in string
{:?} 多行链     :
    | 处理成绩文件 bad.txt 时出错
    |
    | Caused by:
    |     0: 不是合法整数
    |     1: invalid digit found in string
```

- `{}`：只有最外层；
- `{:#}`：整条链，用 `: ` 连接（适合日志一行）；
- `{:?}`：多行 `Caused by:`（适合给用户看）；`main` 返回 `anyhow::Error` 时 stderr 用的就是这个格式。

遍历链、找根因、取回具体类型：

```text
chain[0] = 处理成绩文件 bad.txt 时出错
chain[1] = 不是合法整数
chain[2] = invalid digit found in string
root_cause = invalid digit found in string
downcast 成 DataError::Parse,底层 = invalid digit found in string
```

```rust,ignore
for (i, cause) in err.chain().enumerate() { /* ... */ }
let root = err.root_cause();
if let Some(DataError::Parse(inner)) = err.downcast_ref::<DataError>() { /* 穿透 context 层，取回具体类型 */ }
```

让 `main` 返回 `Err`（`cargo run -p lab-ext --bin e09_anyhow_thiserror -- fail`）时，stderr 输出：

```text
Error: 处理成绩文件 bad.txt 时出错

Caused by:
    0: 不是合法整数
    1: invalid digit found in string
```

退出码是 1。加上 `RUST_BACKTRACE=1`，`anyhow` 还会在末尾附上**错误创建处**的回溯。

| anyhow 的 API | 作用 |
|---|---|
| `anyhow::Result<T>` | `Result<T, anyhow::Error>` |
| `.context("msg")` / `.with_context(\|\| ...)` | 给 `Result` / `Option` 加一层上下文（后者惰性） |
| `anyhow!("...")` | 构造一个 `anyhow::Error` |
| `bail!("...")` | `return Err(anyhow!(...))` |
| `ensure!(cond, "...")` | 条件不成立就 `bail!` |
| `err.chain()` / `err.root_cause()` | 遍历 / 根因 |
| `err.downcast_ref::<T>()` / `downcast::<T>()` / `is::<T>()` | 取回具体类型 |

> 🛠️ 社区实践：
> - 同类选择：**`eyre` + `color-eyre`**（`anyhow` 的分支，`color-eyre` 会打印带颜色的报告和 SpanTrace，CLI 常用）；**`snafu`**（比 thiserror 重，强调上下文选择器）；**`miette`**（编译器风格的带源码片段的诊断，写语言工具/解析器用）。
> - 应用代码也想要具体错误？可以在应用里 `thiserror` 定义自己的错误枚举，顶层再转 `anyhow`。
> - 写库：**不要**把 `anyhow::Error` 放进公共 API——使用者无法 `match`；也不要对外 re-export `anyhow` 的类型。
> - `std::error::Error` 的 `source` 链和 `Box<dyn Error>` 是 `anyhow` 的基础，所以先把本章 9.2.9 / 9.2.10 看明白，`anyhow` 就没有任何神秘之处。

---

## 9.7 `Result` / `Option` 的转换与组合子

> 配套演示：`cargo run -p lab --bin c09_conversions`（每个方法一行 `表达式 => 结果`，可以直接当备忘表）

`Result` 和 `Option` 的方法很多，有规律可循。下表按"我手上有 A，想变成 B"整理（`T`、`E` 是类型，`f`、`g` 是闭包）：

### 9.7.1 总表

| 想做什么 | 方法 | 例子 | 结果 |
|---|---|---|---|
| `Option<T>` → `Result<T, E>`（补错误） | `ok_or(e)` / `ok_or_else(\|\| e)` | `None.ok_or("没有值")` | `Err("没有值")` |
| `Result<T, E>` → `Option<T>`（丢错误） | `ok()` | `Err("boom").ok()` | `None` |
| `Result<T, E>` → `Option<E>`（丢成功值） | `err()` | `Err("boom").err()` | `Some("boom")` |
| 改成功值 | `map(f)` | `Ok(2).map(\|x\| x*10)` | `Ok(20)` |
| 改错误值 | `map_err(f)` | `Err("boom").map_err(\|e\| e.len())` | `Err(4)` |
| 两边一起处理 | `map_or(默认, f)` / `map_or_else(g, f)` | `Err("boom").map_or_else(\|e\| e.len() as i32, \|x\| x+1)` | `4` |
| 下一步本身也会失败（flat_map） | `and_then(f)` | `Ok(8).and_then(half).and_then(half)` | `Ok(2)` |
| 出错时尝试恢复 | `or_else(f)` | `Err("x").or_else(\|_\| Ok(0))` | `Ok(0)` |
| 给默认值 | `unwrap_or(v)` / `unwrap_or_else(f)` / `unwrap_or_default()` | `"x".parse().unwrap_or(-1)` | `-1` |
| 过滤 | `filter(pred)`（Option） | `Some(3).filter(\|x\| x%2==0)` | `None` |
| 两个 Option 合并 | `zip` / `xor` / `or` / `and` | `Some(3).zip(Some('a'))` | `Some((3, 'a'))` |
| `Option<Result<T,E>>` ↔ `Result<Option<T>,E>` | `transpose()` | `Some(Err("e")).transpose()` | `Err("e")` |
| `Option<Option<T>>` → `Option<T>` | `flatten()` | `Some(Some(1)).flatten()` | `Some(1)` |
| 不夺取所有权地看一眼 | `as_ref()` / `as_mut()` / `as_deref()` | `Some(String).as_deref()` | `Option<&str>` |
| 取走并留下 `None` | `take()` / `replace(v)` | `slot.take()` | 原位置变 `None` |
| 为 `None` 时初始化 | `get_or_insert_with(f)` | `cache.get_or_insert_with(Vec::new).push(1)` | 就地初始化 |
| 看一眼错误（日志），不改变结果 | `inspect_err(f)` | `res.inspect_err(\|e\| log(e))` | 原样返回 |
| 判断 | `is_ok_and(f)` / `is_err_and(f)` / `is_some_and(f)` | `Some(3).is_some_and(\|x\| x>2)` | `true` |

最容易记混的几对：

- **`ok_or` vs `ok()`**：前者 `Option → Result`，后者 `Result → Option`。
- **`map` vs `and_then`**：闭包返回**普通值**用 `map`；闭包返回 **`Result` / `Option`** 用 `and_then`（否则得到嵌套的 `Ok(Ok(..))`）。
- **`unwrap_or(x)` vs `unwrap_or_else(f)`**：`x` 是**急切求值**的（即使不需要也会构造），`f` 是惰性的。默认值构造有成本（分配、调用函数、`format!`）一律用 `_else` 版本。`ok_or` / `ok_or_else` 同理。

`c09_conversions` 步骤 4 实测：

```text
Ok::<i32, String>(8).and_then(half).and_then(half)         => Ok(2)
Ok::<i32, String>(6).and_then(half).and_then(half)         => Err("3 是奇数")
Ok::<i32, String>(8).map(half)                             => Ok(Ok(4))
Ok::<i32, String>(8).map(half).and_then(|r| r)             => Ok(4)
```

### 9.7.2 `Option<Result>` 与 `Result<Option>` 的翻转：`transpose`

场景：一个**可选**的配置字符串——有就解析，没有就是 `None`，**解析失败才算错误**。这时你手里是 `Option<&str>`，要得到 `Result<Option<u16>, ParseIntError>`：

```rust
use std::num::ParseIntError;

fn parse_opt(s: Option<&str>) -> Result<Option<u16>, ParseIntError> {
    s.map(str::parse::<u16>) // Option<Result<u16, _>>
        .transpose() // Result<Option<u16>, _>
}

fn main() {
    println!("{:?}", parse_opt(Some("8080"))); // Ok(Some(8080))
    println!("{:?}", parse_opt(None)); // Ok(None)
    println!("{:?}", parse_opt(Some("abc")).map_err(|e| e.to_string())); // Err("invalid digit found in string")
}
```

`p07_log_analyzer` 的 `parse_line` 里解析可选的 `latency=35ms` 用的就是这个套路。

### 9.7.3 迭代器 + `Result`：`collect`、`sum`、`partition`、`try_fold`

```rust
fn main() {
    let good = ["1", "2", "3"];
    let bad = ["1", "x", "3", "y"];

    // collect::<Result<Vec<_>, _>>()：全成功才成功；遇到第一个 Err 就短路
    let r1 = good.iter().map(|s| s.parse::<i32>()).collect::<Result<Vec<_>, _>>();
    let r2 = bad.iter().map(|s| s.parse::<i32>()).collect::<Result<Vec<_>, _>>();
    println!("{r1:?}"); // Ok([1, 2, 3])
    println!("{:?}", r2.map_err(|e| e.to_string())); // Err("invalid digit found in string")

    // 同理 Option：任何一个是 None 整体就是 None
    let o = bad.iter().map(|s| s.parse::<i32>().ok()).collect::<Option<Vec<_>>>();
    println!("{o:?}"); // None

    // sum / product 也能直接对 Result 求
    println!("{:?}", good.iter().map(|s| s.parse::<i32>()).sum::<Result<i32, _>>()); // Ok(6)

    // 想"全部处理，成功失败分开保存"：partition
    let (oks, errs): (Vec<_>, Vec<_>) = bad.iter().map(|s| s.parse::<i32>()).partition(Result::is_ok);
    let oks: Vec<i32> = oks.into_iter().map(Result::unwrap).collect();
    let errs: Vec<String> = errs.into_iter().map(|e| e.unwrap_err().to_string()).collect();
    println!("{oks:?} {errs:?}"); // [1, 3] ["invalid digit found in string", "invalid digit found in string"]

    // 只要成功的：filter_map(Result::ok) / flatten
    let nums: Vec<i32> = bad.iter().filter_map(|s| s.parse().ok()).collect();
    println!("{nums:?}"); // [1, 3]

    // try_fold：带短路的 fold
    let total = good.iter().try_fold(0i32, |acc, s| s.parse::<i32>().map(|n| acc + n));
    println!("{total:?}"); // Ok(6)
}
```

遇到错误时想知道"是哪个元素错了"，在 `map` 里 `map_err` 加上下文：

```rust
fn main() {
    let items = ["1", "x", "3"];
    let r: Result<Vec<i32>, String> = items
        .iter()
        .enumerate()
        .map(|(i, s)| s.parse::<i32>().map_err(|e| format!("第 {i} 项 {s:?}: {e}")))
        .collect();
    println!("{r:?}"); // Err("第 1 项 \"x\": invalid digit found in string")
}
```

> 🛠️ 社区实践：`itertools` 提供 `process_results`、`partition_result`（把 `Iterator<Item = Result<T, E>>` 拆成 `(Vec<T>, Vec<E>)`）等便利方法；并行版本 `rayon` 的 `par_iter().map(..).collect::<Result<Vec<_>, _>>()` 同样支持。

### 9.7.4 `Result` 与 `Option` 的"大小比较"小知识

```rust
fn main() {
    println!("{}", Some(3) > None); // true —— None 小于任何 Some
    println!("{}", Ok::<i32, i32>(1) < Err(0)); // true —— 派生 Ord 按变体声明顺序：Ok < Err
}
```

## 9.8 错误处理决策清单

写每一个可能失败的函数时，自上而下问自己：

1. **失败是 bug 还是预期内？** bug → `panic!` / `assert!` / `unreachable!`；预期内 → `Result`。
2. **调用者能做出不同的反应吗？** 能 → 自定义枚举；不能 → `Box<dyn Error + Send + Sync>` / `anyhow`。
3. **有底层原因吗？** 有 → 实现 `source()`（`thiserror` 的 `#[source]` / `#[from]`）；`Display` 不要重复它。
4. **有上下文吗？**（哪个文件、第几行、哪个字段、哪个 ID）→ 放进错误，或 `.context(...)`。
5. **我是库还是应用？** 库 → 具体错误 + 文档里写清 `# Errors` 与 `# Panics`；应用 → 顶层统一报告、设置退出码。
6. **能让类型替我校验吗？** 能 → newtype + `TryFrom` / `FromStr`，让非法状态无法构造。
7. **`unwrap` / `expect` 的消息写了"为什么不会失败"吗？**
8. **日志只记一次**：同一个错误在传播链上只在最外层（或边界）记录一次，别每层 `?` 前都 `log::error!`，否则一个错误刷出 N 行重复日志。

标准库给每个返回 `Result` 的公开函数的文档里，约定写 `# Errors`（什么情况返回 `Err`）和 `# Panics`（什么情况会 panic）两节，自己写库时照做。

---

## 速查表

| 想做什么 | 写法 / 关键字 | 见哪一节 |
|---|---|---|
| 主动崩溃并打印消息 | `panic!("...")` | 9.1.1 |
| 看调用栈 | `RUST_BACKTRACE=1`（`full` 更详细） | 9.1.2 |
| panic 时不展开、体积更小 | `[profile.release] panic = "abort"` | 9.1.3 |
| 接住 panic（边界处，极少用） | `std::panic::catch_unwind` | 9.1.5 |
| 自定义 panic 输出 | `std::panic::set_hook` | 9.1.6 |
| 表示"可能失败" | `Result<T, E>` | 9.2 |
| 按错误种类分流 | `match e.kind() { ErrorKind::NotFound => .. }` | 9.2.2 |
| 出错就崩溃（并写明理由） | `.expect("为什么不会失败")` | 9.2.3 |
| 出错给默认值 | `unwrap_or` / `unwrap_or_else` / `unwrap_or_default` | 9.2.3 |
| 拿不到就提前返回 | `let Some(x) = .. else { return .. };` | 9.2.4 |
| 把错误交给调用者 | `?` | 9.2.6 |
| 让 `?` 转换错误类型 | `impl From<A> for MyError` | 9.2.7 |
| `?` 用在 Option | `x.get(0)?` | 9.2.8 |
| `Option` → `Result` | `.ok_or("msg")?` / `.ok_or_else(\|\| ..)?` | 9.2.8、9.7 |
| `Result` → `Option` | `.ok()?` | 9.2.8、9.7 |
| main 里用 `?` | `fn main() -> Result<(), Box<dyn Error>>` | 9.2.8 |
| 自己决定退出码 | `-> ExitCode` / `ExitCode::from(n)` | 9.2.8 |
| 立即退出（不运行 Drop） | `std::process::exit(n)` | 9.2.8 |
| 装下任何错误 | `Box<dyn Error>` / `Box<dyn Error + Send + Sync>` | 9.2.9 |
| 取回具体错误类型 | `err.downcast_ref::<T>()` | 9.2.9 |
| 错误链 | `Error::source()` | 9.2.10 |
| 测试里用 `?` | `#[test] fn t() -> Result<(), Box<dyn Error>>` | 9.2.11 |
| 前置条件被破坏就崩溃 | `assert!` / `assert_eq!` / `# Panics` 文档 | 9.3.3、9.5.1 |
| 类型即校验 | newtype + 私有字段 + `TryFrom` / `FromStr` | 9.3.4 |
| 仅 debug 检查 | `debug_assert!` | 9.5.2 |
| 占位 / 不支持 / 不可能 | `todo!` / `unimplemented!` / `unreachable!` | 9.5.3 |
| panic 报告调用者位置 | `#[track_caller]` | 9.5.4 |
| 库的错误类型 | `thiserror`：`#[derive(Error)]`、`#[from]`、`#[source]` | 9.6.1 |
| 应用的错误类型 | `anyhow`：`Result`、`.context()`、`bail!`、`ensure!` | 9.6.2 |
| 转换 / 组合子 | `map` / `map_err` / `and_then` / `transpose` | 9.7 |
| 全成功才成功 | `collect::<Result<Vec<_>, _>>()` | 9.7.3 |
| `Option<Result>` ↔ `Result<Option>` | `.transpose()` | 9.7.2 |

## 常见编译错误

以下消息都是在本机（rustc 1.97.1）上实际观察到的。

| 错误码 | 含义 | 最小触发 | 修复 |
|---|---|---|---|
| **E0277** | `?` 用在返回 `()` 的函数里（`main` 常见） | `fn main() { let n: i32 = "5".parse()?; }` | 改成 `fn main() -> Result<(), Box<dyn Error>>`；或 `match` / `unwrap_or_else` 就地处理 |
| **E0277** | 在返回 `Result` 的函数里对 `Option` 用 `?`（或反过来） | `fn f(v: &[i32]) -> Result<i32, String> { v.first()?; .. }` | `.ok_or("msg")?`；反向用 `.ok()?` |
| **E0277** | `?` 找不到 `From` 转换 | `fn f() -> Result<i32, MyErr> { "1".parse::<i32>()?; .. }`<br>消息：`` `?` couldn't convert the error to `MyErr` `` | `impl From<ParseIntError> for MyErr`；或 `.map_err(...)` |
| **E0277** | 想放进 `Box<dyn Error>` 的类型没实现 `Error` | `Err(E)?` 其中 `struct E;`<br>消息：`` `?` couldn't convert the error: `E: std::error::Error` is not satisfied `` | 给 `E` 实现 `Debug + Display + Error` |
| **E0277** | 实现 `Error` 却没有 `Display`（或 `Debug`） | `impl Error for E {}` 但 `E` 无 `Display`<br>消息：`` `E` doesn't implement `std::fmt::Display` `` | 补上 `Display`（`Error` 的 supertrait 是 `Debug + Display`） |
| **E0277** | 错误含有非 `Send` 的字段，无法放进 `Box<dyn Error + Send + Sync>` | 错误里有 `Rc<i32>`<br>消息：`` `Rc<i32>` cannot be sent between threads safely `` | 换 `Arc`，或不要求 `Send + Sync` |
| **E0277** | `unwrap` 要求 `E: Debug` | `Result<i32, E>` 的 `E` 没 derive `Debug`<br>消息：`` `E` doesn't implement `Debug` `` | `#[derive(Debug)]` |
| **E0308** | 忘了写 `Ok(..)`，函数体以 `()` 结尾 | `fn f() -> Result<(), String> { println!("hi"); }` | 末尾加 `Ok(())` |
| **E0308** | `Result<File, _>` 被当成 `File` 用 | `let f: File = File::open("x");` | `?` / `unwrap` / `match` 取出 |
| **E0308** | `let ... else` 的 else 块没有发散 | `let Ok(n) = r else { println!("bad"); };`<br>消息：`` `else` clause of `let...else` does not diverge `` | 加 `return` / `panic!` / `continue` |
| **E0004** | `match` 没覆盖 `Err` | `match r { Ok(n) => .. }`<br>消息：``non-exhaustive patterns: `Err(_)` not covered`` | 加 `Err(e) => ..` 分支 |
| **E0451** | 外部构造含私有字段的结构体 | `guess::Guess { value: 1000 }` | 通过 `new` / `try_new` 构造 |
| **E0271 / E0284** | 推断不出错误类型（用 `?` 且没标注 `parse` 的目标类型） | `let x: i32 = s.parse()?;` 在返回 `Result<_, MyErr>` 的函数里 | 写 `parse::<i32>()`，让真正的错误浮出来 |
| 警告 `unused_must_use` | 丢弃了 `Result` | `File::open("a");` | `let _ = ..;`（明确忽略）或处理它 |

## 动手实验

1. `cargo run -p lab --bin c09_panic_basics`：看一圈 panic 的常见来源和消息；再 `RUST_BACKTRACE=1 cargo run -p lab --bin c09_panic_basics -- backtrace`，在输出里找到 `inner_b`。**实验**：把 `Cargo.toml` 里 `[profile.dev]` 临时加上 `panic = "abort"`，观察 `catch_unwind` 失效、进程以 SIGABRT 终止（试完改回来）。
2. `cargo run -p lab --bin c09_result_basics`：把 `step_parse_errors` 的 `_ =>` 兜底删掉，看 **E0004**。
3. `cargo run -p lab --bin c09_question_mark`：删掉 `impl From<ParseIntError> for AppError`，看 `?` 的 **E0277**。
4. `cargo run -p lab --bin c09_conversions`：对着输出，自己手写几个新表达式（`Some(5).ok_or(..)`、`Err(..).or_else(..)` 等），预测再运行。
5. `cargo run -p lab --bin c09_custom_error`：把 `source()` 里的 `Some(e)` 改成 `None`，看打印链被截断。
6. `cargo run -p lab --bin c09_main_result -- fail`，然后 `echo $?`；再试 `custom`、`pretty`、`exitcode`、`exit`、`panic`，对照 9.2.8 的表格。
7. `cargo run -p lab --bin c09_validation`：新增一个 `Percent` 类型（0..=100），同时实现 `TryFrom<i32>` 与 `FromStr`。
8. `cargo run -p lab --bin c09_assert_macros`，再 `cargo run --release -p lab --bin c09_assert_macros`：对比 `debug_assert!` 步骤中 `counter` 的值；`cargo test -p lab --bin c09_assert_macros` 看 4 个测试。把测试里的 `"42"` 改成 `"x"`，看返回 `Err` 如何让测试失败。
9. `cargo run -p lab-ext --bin e09_anyhow_thiserror`（再加 `-- fail`）：对比 `{}` / `{:#}` / `{:?}` 三种格式；去掉某个 `.context(...)`，看链少了一层。
10. **综合练习** `cargo run -p lab --bin p07_log_analyzer`：分别试 `-- --strict`、`-- --file /no/such.log`、`-- --top x`、`-- --level warn --top 2`，对照源码里每一种失败路径的 `Result` 流转；读 `error.rs` 看 `ParseError` / `AppError` 的 `source()` 链，读 `model.rs` 看 `transpose` 与 `collect::<Result<_, _>>()`。

## 自测题

1. Rust 里"可恢复错误"和"不可恢复错误"分别用什么机制？各举两个例子。

   <details><summary>答案</summary>

   可恢复：`Result<T, E>`，例如文件不存在、字符串解析失败；不可恢复：`panic!`，例如数组下标越界、`unwrap` 一个 `None`、除以零。
   </details>

2. panic 时"展开（unwind）"和"中止（abort）"有什么区别？怎么切换？`catch_unwind` 在 abort 下还有用吗？

   <details><summary>答案</summary>

   展开：沿调用栈往回走，逐层 drop 局部变量后结束线程；中止：立即终止进程，不清理。在 `Cargo.toml` 的 `[profile.xxx]` 里设置 `panic = "abort"`。abort 模式下 `catch_unwind` 不起作用（没有展开可接）。
   </details>

3. `RUST_BACKTRACE=1` 和 `=full` 的区别？在回溯里怎么快速找到自己代码的位置？

   <details><summary>答案</summary>

   `1` 打印过滤后的精简回溯；`full` 打印全部帧（含运行时内部帧）。回溯从上往下是最近到最早调用，往下找**第一个带你自己 crate 名和 `at 文件:行:列` 的帧**，那就是问题起点。
   </details>

4. `?` 运算符做了哪两件事？它可以用在哪些函数里？为什么在 `fn main()` 里直接写 `?` 会编译失败？

   <details><summary>答案</summary>

   成功就取出 `Ok` 里的值；失败就 `return Err(From::from(e))`（包含错误类型转换）。只能用在返回 `Result` / `Option`（或其他实现了 `FromResidual` 的类型）的函数里。`main` 默认返回 `()`，不兼容，得到 E0277；改成 `fn main() -> Result<(), Box<dyn Error>>` 即可。
   </details>

5. 函数返回 `Result<i32, MyError>`，里面对 `s.parse::<i32>()?` 报错 "couldn't convert the error to MyError"。怎么修？

   <details><summary>答案</summary>

   给 `MyError` 实现 `From<ParseIntError>`（`?` 会自动调用）；或者 `s.parse::<i32>().map_err(|e| MyError::Parse(e))?` 手动转换；用 `thiserror` 时给变体加 `#[from]`。
   </details>

6. `main` 返回 `Err(e)` 时，进程退出码是多少？stderr 打印的是 `Display` 还是 `Debug`？panic 的退出码呢？

   <details><summary>答案</summary>

   退出码 1；打印 `Error: {e:?}`（`Debug` 格式）。panic 使主线程结束时退出码是 101。想自己控制，`main` 返回 `ExitCode`，或者手写更友好的 `Debug`。
   </details>

7. `unwrap_or(expensive())` 与 `unwrap_or_else(|| expensive())` 有什么区别？`ok_or` 与 `ok_or_else` 呢？

   <details><summary>答案</summary>

   `unwrap_or(x)` 的参数**急切求值**，即使 `Ok`/`Some` 时用不到也会计算；`unwrap_or_else(f)` 是惰性的，只有失败时才调用闭包。`ok_or` / `ok_or_else` 同理。默认值构造有成本时用 `_else` 版本。
   </details>

8. `["1", "x", "3"].iter().map(|s| s.parse::<i32>()).collect::<Result<Vec<_>, _>>()` 的结果是什么？它会继续处理 `"3"` 吗？

   <details><summary>答案</summary>

   `Err(ParseIntError { kind: InvalidDigit })`。遇到第一个 `Err` 就短路，不会再处理后面的元素。
   </details>

9. 我想让 `Option<&str>` 解析为 `Result<Option<u16>, ParseIntError>`，用哪个方法？

   <details><summary>答案</summary>

   `s.map(str::parse::<u16>).transpose()`——`map` 之后得到 `Option<Result<u16, _>>`，`transpose` 翻转成 `Result<Option<u16>, _>`。
   </details>

10. 库应该返回 `Box<dyn Error>` 还是具体的错误枚举？应用的 `main` 呢？`thiserror` 和 `anyhow` 各自解决什么问题？

    <details><summary>答案</summary>

    库返回具体错误枚举（调用者需要 `match`）。应用层可以用 `Box<dyn Error>` 或 `anyhow::Error`，只要能报告即可。`thiserror` 用 derive 生成错误类型的 `Display` / `Error` / `From` 样板，保留具体类型；`anyhow` 提供万能的 `anyhow::Error`，加 `.context()`，擦除具体类型，适合应用。
    </details>

11. 什么时候该 `panic!`，什么时候该返回 `Result`？`expect` 的消息应该写什么？

    <details><summary>答案</summary>

    调用者违反契约 / 内部不变量被破坏 / 继续运行会更糟 → `panic!`；预期内会失败（IO、解析、网络、用户输入）→ `Result`。`expect` 的消息应该陈述"为什么我认为这里不会失败"（不变量），而不是复述错误。
    </details>

12. `debug_assert!` 与 `assert!` 的区别？为什么断言里不该有副作用？

    <details><summary>答案</summary>

    `assert!` 在所有构建里检查；`debug_assert!` 只在 debug 构建（`debug_assertions` 开启）里检查，release 里整个被删掉。如果断言里有副作用（如自增计数器），debug 与 release 的行为就不同。
    </details>

13. `#[track_caller]` 有什么用？

    <details><summary>答案</summary>

    让函数里发生的 panic（以及 `Location::caller()`）报告**调用者**的位置而不是函数内部位置。标准库的 `unwrap`、`expect`、下标都用了它，所以 panic 消息指向你的代码行。
    </details>

14. 为什么 `Guess` 的字段要私有？什么情况下用 `new`（panic），什么情况下用 `try_new` / `TryFrom` / `FromStr`（Result）？

    <details><summary>答案</summary>

    私有字段 + 只能通过构造函数创建，保证拿到的实例一定合法，防止外部绕过校验。调用者传了违反契约的值（调用者的 bug）→ `new` + panic + `# Panics` 文档；值来自外部输入（预期会出错）→ `Result` 版本。
    </details>

## 关键词索引

| 术语 / 项目 | 位置 |
|---|---|
| `abort`、`panic = "abort"` | 9.1.3 |
| `anyhow`、`Context`、`bail!`、`ensure!`、`anyhow!` | 9.6.2 |
| `and_then`、`or_else`、`map`、`map_err`、`map_or` | 9.7.1 |
| `assert!`、`assert_eq!`、`assert_ne!` | 9.5.1 |
| `backtrace`、`RUST_BACKTRACE` | 9.1.2 |
| `Box<dyn Error>`、`Box<dyn Error + Send + Sync>` | 9.2.9 |
| `catch_unwind`、`AssertUnwindSafe`、`resume_unwind` | 9.1.5、9.1.7 |
| `collect::<Result<Vec<_>, _>>()` | 9.7.3 |
| `debug_assert!` | 9.5.2 |
| `downcast_ref` | 9.2.9 |
| `Error` trait、`source()` | 9.2.9、9.2.10 |
| `ErrorKind`、`io::Error` | 9.2.2 |
| `ExitCode`、`Termination` | 9.2.8 |
| `expect`、`unwrap`、`unwrap_or*` | 9.2.3 |
| `From`、`?` 的错误转换 | 9.2.7 |
| `FromStr`、`parse` | 9.3.4 |
| `inspect_err` | 9.7.1 |
| `let ... else` | 9.2.4 |
| `main` 返回 `Result` | 9.2.8 |
| `#[non_exhaustive]` | 9.2.2、9.4.1 |
| `ok()`、`ok_or`、`ok_or_else`、`err()` | 9.7.1 |
| `Option` 上的 `?` | 9.2.8 |
| `panic!`、`panic_any`、`set_hook`、`take_hook` | 9.1 |
| `partition`、`try_fold`、`sum::<Result<..>>` | 9.7.3 |
| `process::exit` | 9.2.8 |
| `Result`、`Ok`、`Err` | 9.2 |
| `thiserror`、`#[error]`、`#[from]`、`#[source]` | 9.6.1 |
| `todo!`、`unimplemented!`、`unreachable!` | 9.5.3 |
| `#[track_caller]`、`Location::caller()` | 9.5.4 |
| `transpose`、`flatten` | 9.7.1、9.7.2 |
| `TryFrom`、`try_into` | 9.3.4 |
| `unused_must_use` | 9.0 |
| `unwinding`（展开） | 9.1.3 |
| `# Errors` / `# Panics` 文档约定 | 9.3.3、9.8 |

## 扩展阅读

官方：
- [The Rust Programming Language — ch09](https://doc.rust-lang.org/book/ch09-00-error-handling.html)
- [std::result](https://doc.rust-lang.org/std/result/index.html) · [std::option](https://doc.rust-lang.org/std/option/index.html) · [std::error::Error](https://doc.rust-lang.org/std/error/trait.Error.html) · [std::process::Termination](https://doc.rust-lang.org/std/process/trait.Termination.html) · [std::panic](https://doc.rust-lang.org/std/panic/index.html)
- [Rust by Example：Error handling](https://doc.rust-lang.org/rust-by-example/error.html)
- [Rust API Guidelines：错误类型（C-GOOD-ERR）与文档（C-FAILURE）](https://rust-lang.github.io/api-guidelines/)

社区：
- [Error Handling in Rust — Andrew Gallant (BurntSushi)](https://blog.burntsushi.net/rust-error-handling/)（经典长文，部分 API 较旧，思路仍然适用）
- [Parse, don't validate — Alexis King](https://lexi-lambda.github.io/blog/2019/11/05/parse-don-t-validate/)
- [Rust error handling is perfect actually — Sean Chen (blog)](https://www.sheshbabu.com/posts/rust-error-handling/)（一个对 `thiserror` / `anyhow` 的实用概览）
- crates：[`thiserror`](https://docs.rs/thiserror) · [`anyhow`](https://docs.rs/anyhow) · [`eyre`](https://docs.rs/eyre) / [`color-eyre`](https://docs.rs/color-eyre) · [`snafu`](https://docs.rs/snafu) · [`miette`](https://docs.rs/miette) · [`human-panic`](https://docs.rs/human-panic) · [`nutype`](https://docs.rs/nutype)

上一章：[第 8 章 常见集合](ch08-collections.md)。下一章：[第 10 章 泛型](ch10-generics.md) · [trait](ch10-traits.md) · [生命周期](ch10-lifetimes.md)。
