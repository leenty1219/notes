# x05 · 调试与性能

> 对应官方：[The Rust Book 附录 D：Useful Development Tools](https://doc.rust-lang.org/book/appendix-04-useful-development-tools.html)（rustfmt / rustfix / clippy / rust-analyzer）＋ [The Cargo Book：Profiles](https://doc.rust-lang.org/cargo/reference/profiles.html) ＋ [The Rust Performance Book](https://nnethercote.github.io/perf-book/) ＋ [Rust Reference：panic / backtrace](https://doc.rust-lang.org/std/backtrace/index.html)
>
> 配套演示：
> - `cargo run -p lab --bin d05_dbg_and_panic`（`dbg!`、panic 钩子、`Backtrace`、`catch_unwind`）
> - `cargo run -p lab --bin d05_drop_trace`（用 `Drop` 追踪销毁顺序）
> - `cargo run -p lab --bin d05_lldb_playground`（给调试器准备的靶子程序）
> - `cargo run -p lab --bin d05_overflow_and_sizes`（debug/release 溢出差异 + `size_of` 报告）
> - `cargo run -p lab --bin d05_timing_blackbox` 与 `cargo run --release -p lab --bin d05_timing_blackbox`（debug vs release 实测）
> - `cargo run -p lab-ext --bin d05_tracing`（`tracing` + `tracing-subscriber`）
>
> 难度：进阶　阅读时间：约 80 分钟（可按需跳读）

调试和性能是同一枚硬币的两面：**先正确，再测量，最后才优化**。这一章按这个顺序：

1. 读懂 panic 和回溯
2. 打印式调试（`dbg!`、`{:?}`、`tracing`）
3. 调试器（lldb）
4. 静态检查工具（clippy、rustfmt、miri、sanitizer）
5. 性能：debug 和 release 差多少、怎么测、怎么优化、怎么缩短编译时间

> 本机环境（决定了本章哪些命令能直接跑）：`rustc 1.97.1`（Homebrew，**无 rustup**）、`clippy 0.1.97`、`rustfmt 1.9.0`、Apple `lldb-2100.0.17`、Xcode（有 `xctrace`）。**没有安装**：`cargo-expand`、`cargo-flamegraph`、`samply`、`cargo-bloat`、`cargo-miri`、`sccache`、`rust-analyzer`、`gdb`。未安装的工具，本章只给出安装命令和用法，并标 `[未验证]`。

## 本章你会学到

- 读 panic 信息和 `RUST_BACKTRACE` 回溯
- `dbg!` / `eprintln!` / `{:?}` / `{:#?}` / `todo!` / `unimplemented!` / `unreachable!` 的分工
- `std::backtrace::Backtrace` 与自定义 panic 钩子
- `rust-lldb`（本机可用）与 `rust-gdb`（本机**不可用**）、VS Code CodeLLDB、Xcode 相关选项
- 在 lldb 里查看 `Vec` / `String` / `HashMap`
- `RUST_LOG` + `tracing` / `log` 的用法与一个容易漏掉的 feature
- `cargo test -- --nocapture`、`cargo expand`、miri、sanitizer
- clippy lint 分组、`rustfmt.toml`
- debug vs release 差距（本机实测）、profile 配置项、边界检查、迭代器 vs 循环
- 避免分配、`Cow`、`SmallVec`、哈希、缓存局部性、`#[inline]`、`black_box`
- criterion、flamegraph、Instruments、`cargo bloat`
- 缩短编译时间的办法
- `size_of` 常见类型一览

---

# 第一部分：调试

## 1. 读懂 panic

### 1.1 一条 panic 信息里有什么

```text
thread 'main' (2108377) panicked at bt.rs:2:15:
called `Result::unwrap()` on an `Err` value: ParseIntError { kind: InvalidDigit }
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

逐段读：

| 部分 | 含义 |
|---|---|
| `thread 'main'` | 哪个线程 panic 了（子线程默认叫 `<unnamed>`，可用 `thread::Builder::name` 起名） |
| `(2108377)` | 线程 ID（1.9x 起 panic 信息里带上） |
| `bt.rs:2:15` | 文件:行:列。**这是 panic 的发起点**：`unwrap` 被调用的位置（得益于 `#[track_caller]`），不是标准库内部 |
| 第二行 | panic 消息。`unwrap` 把 `Err` 里的 `Debug` 输出带上，所以要看清是什么错误 |
| `note: run with ...` | 提示你开回溯 |

> 💡 小知识：`unwrap`/`expect`/数组索引等都标了 `#[track_caller]`，所以 panic 位置指向**你的代码**那一行，不是 `core::result` 里。想让自己的函数也这样，给它加 `#[track_caller]`。

### 1.2 `RUST_BACKTRACE`

```text
RUST_BACKTRACE=1 cargo run      # 精简回溯（隐藏运行时内部帧）
RUST_BACKTRACE=full cargo run   # 完整回溯（含全部帧）
RUST_LIB_BACKTRACE=0 ...        # 只控制库代码（如 Backtrace::capture）的回溯
```

本机用下面这个程序实测（`rustc -g`，等价于 dev 配置的调试信息）：

```text
fn parse(s: &str) -> i32 { s.parse().unwrap() }
fn run(items: &[&str]) -> i32 { items.iter().map(|s| parse(s)).sum() }
fn main() { println!("{}", run(&["1", "2", "x3"])); }
```

输出（节选，`RUST_BACKTRACE=1`）：

```text
thread 'main' (2108394) panicked at bt.rs:2:15:
called `Result::unwrap()` on an `Err` value: ParseIntError { kind: InvalidDigit }
stack backtrace:
   0: __rustc::rust_begin_unwind
   1: core::panicking::panic_fmt
   2: core::result::unwrap_failed
   3: <core::result::Result<i32, core::num::error::ParseIntError>>::unwrap
             at /opt/homebrew/Cellar/rust/1.97.1_1/lib/rustlib/src/rust/library/core/src/result.rs:1233:23
   4: bt::parse
             at ./bt.rs:2:15
   5: bt::run::{closure#0}
             at ./bt.rs:5:26
   6: core::iter::adapters::map::map_fold::<...>::{closure#0}
   ...
  11: bt::run
             at ./bt.rs:5:36
  12: bt::main
             at ./bt.rs:8:20
  13: <fn() as core::ops::function::FnOnce<()>>::call_once
```

**读回溯的诀窍**：

1. 栈是倒着的：**第 0 帧是 panic 现场（最内层），最后一帧是最外层**。
2. 前几帧（`rust_begin_unwind`、`panic_fmt`、`unwrap_failed`）是标准库的 panic 机制，直接跳过。
3. **找第一个以你的 crate 名开头的帧**——这里是 `4: bt::parse at ./bt.rs:2:15`。这就是出事的位置。
4. 再往下看 `bt::run`、`bt::main`，就知道是从哪条调用链走到这里的。
5. 中间一大串 `core::iter::adapters::map::...` 是迭代器适配器展开的帧——迭代器链越长这段越吓人，别被吓到。

> ⚠️ 坑：**release 构建回溯会缺信息**。默认 release 没有调试信息，行号可能缺失、函数被内联后帧会"消失"。想在 release 下也有回溯行号，在 `Cargo.toml` 里加 `[profile.release] debug = "line-tables-only"`。

> ⚠️ 坑：回溯里的符号名在 1.97 起默认使用 **v0 符号混淆**（见 [x07](x07-editions-and-new-features.md) 1.97 小节）。旧版 lldb/perf/Instruments 偶尔显示不出名字。本机 lldb 实测正常。

> 🧠 对比：Swift/iOS 崩溃日志（`.crash`、Xcode Organizer）的"Thread 0 Crashed"调用栈，读法一致：从最上面一帧开始，找第一个属于你的 App 的帧。

### 1.3 `std::backtrace::Backtrace`：自己拿回溯

不 panic 也能在任何地方捕获当前调用栈（常用于错误类型里记录"错误是在哪里产生的"）。

```rust
use std::backtrace::Backtrace;

fn main() {
    // force_capture：无视环境变量强制抓取（有开销）
    let bt = Backtrace::force_capture();
    let text = bt.to_string();
    println!("回溯行数 > 0: {}", text.lines().count() > 0);

    // capture：只有 RUST_BACKTRACE / RUST_LIB_BACKTRACE 开启才真正抓取，否则返回 Disabled（几乎零开销）
    let lazy = Backtrace::capture();
    println!("{:?}", lazy.status());
    // 输出: 回溯行数 > 0: true
    //       Disabled   （未设置 RUST_BACKTRACE 时）
}
```

`anyhow::Error` 在 `RUST_BACKTRACE=1` 时会自动带回溯；`thiserror` 配合 `#[backtrace]` / `Backtrace` 字段也可以。见 [ch09-error-handling.md](ch09-error-handling.md)。

### 1.4 自定义 panic 钩子

`std::panic::set_hook` 替换默认的 panic 打印逻辑，用于：把 panic 写进日志文件、上报崩溃监控、给用户展示友好提示。

```rust
use std::panic;

fn main() {
    panic::set_hook(Box::new(|info| {
        let loc = info
            .location()
            .map(|l| format!("{}:{}", l.file(), l.line()))
            .unwrap_or_default();
        // payload 是 &str（字面量 panic）或 String（格式化 panic）
        let msg = if let Some(s) = info.payload().downcast_ref::<&str>() {
            s.to_string()
        } else if let Some(s) = info.payload().downcast_ref::<String>() {
            s.clone()
        } else {
            "<非字符串>".into()
        };
        println!("[钩子] {loc} 发生 panic：{msg}");
    }));

    let r = panic::catch_unwind(|| {
        let v: Vec<i32> = vec![];
        v[3]
    });
    println!("接住了: {}", r.is_err());
    let _ = panic::take_hook(); // 恢复默认钩子
}
```

实测 `d05_dbg_and_panic` 输出：

```text
[钩子] 在 lab/src/bin/d05_dbg_and_panic.rs:24 发生 panic：attempt to divide by zero
catch_unwind 返回 is_err = true
```

> ⚠️ 坑：`catch_unwind` **不是**异常处理。Rust 的错误处理靠 `Result`；`catch_unwind` 只用于边界场景（FFI 回调、线程池保护、测试框架）。在 `panic = "abort"` 的配置里它**完全不起作用**——进程直接终止。

> 💡 小知识：panic 默认**展开**（unwind）调用栈，沿途调用局部变量的 `Drop`。用 `d05_drop_trace` 亲眼看到 `guard` 在 panic 时被销毁。`panic = "abort"` 则跳过展开，二进制更小、略快，但失去 `Drop` 清理与 `catch_unwind`。

## 2. 打印式调试

打印是最常用、最便宜的调试手段。Rust 里有分工明确的几件套：

| 工具 | 输出到 | 特点 | 适合 |
|---|---|---|---|
| `println!` / `print!` | stdout | 程序正常输出 | 正常结果 |
| `eprintln!` / `eprint!` | **stderr** | 不污染管道里的数据 | 调试信息、错误 |
| `dbg!(expr)` | stderr | 打印 `文件:行:列 表达式 = 值`，**并把值原样返回** | 临时查看一个表达式 |
| `{:?}` / `{:#?}` | （格式化标记） | `Debug` 一行 / 多行美化 | 看结构体/集合内容 |
| `assert!` / `assert_eq!` | panic | 失败时给出两边值 | 不变量 |
| `todo!()` / `unimplemented!()` / `unreachable!()` | panic | 占位 | 未写完的路径 |

### 2.1 `dbg!`

```rust
#[derive(Debug)]
struct Point {
    x: i32,
    y: i32,
}

fn main() {
    let a = 21;
    let b = dbg!(a * 2) + 1; // dbg! 返回表达式的值，可以直接嵌在计算里
    println!("b = {b}");

    let p = Point { x: 1, y: 2 };
    dbg!(&p); // 传引用：dbg!(p) 会 move 走 p（因为它返回值的所有权）
    println!("{}", p.x + p.y);
    // 输出: b = 43
    //       3
}
```

`dbg!` 的 stderr 输出（实测）：

```text
[lab/src/bin/d05_dbg_and_panic.rs:30:13] a * 2 = 42
[lab/src/bin/d05_dbg_and_panic.rs:33:5] &p = Point {
    x: 1,
    y: 2,
}
```

要点：

- 输出的是 **`{:#?}` 美化格式**，所以类型必须实现 `Debug`。
- `dbg!(x)` **拿走所有权并还回来**（返回 `x`）。写 `dbg!(v);` 后再用 `v` 会 E0382。传 `&v` 即可。
- `dbg!()` 无参数：只打印位置，用来确认"代码是否走到这里"。
- `dbg!(a, b)`：多个参数返回元组。
- **release 构建里 `dbg!` 仍然会打印**（和 `debug_assert!` 不同）。提交代码前用 clippy 的 `dbg_macro` lint（restriction 组）拦住忘记删除的 `dbg!`。

> 🧠 对比：Swift 的 `dump(x)` 最接近；Python 的 `print(f"{x=}")`；JS 的 `console.log({x})`。

### 2.2 `{:?}` 与 `{:#?}`

```rust
use std::collections::HashMap;

#[derive(Debug)]
enum Kind {
    Cat,
    Dog { age: u8 },
}

#[derive(Debug)]
struct Pet {
    name: String,
    kind: Kind,
    tags: Vec<&'static str>,
}

fn main() {
    let pet = Pet { name: "Mimi".into(), kind: Kind::Dog { age: 3 }, tags: vec!["a", "b"] };
    println!("{:?}", pet);
    println!("{:#?}", pet);
    let mut m = HashMap::new();
    m.insert("k", Kind::Cat);
    println!("{m:?}");
    // 输出: Pet { name: "Mimi", kind: Dog { age: 3 }, tags: ["a", "b"] }
    //       Pet {
    //           name: "Mimi",
    //           kind: Dog {
    //               age: 3,
    //           },
    //           tags: [
    //               "a",
    //               "b",
    //           ],
    //       }
    //       {"k": Cat}
}
```

小技巧：

- `{x:?}`（变量内联）、`{x:#?}`、`{x:>8}`（对齐）、`{x:.2}`（小数）、`{x:#x}`（十六进制带前缀）、`{x:#010b}`（二进制补零）。
- 自己实现 `Debug` 时用 `f.debug_struct("Name").field("a", &self.a).finish()`，`{:#?}` 自动得到美化版；不要手写 `write!`。
- 对于含敏感字段的类型（密码），手动实现 `Debug` 打码，别用 `derive`。

### 2.3 `todo!` / `unimplemented!` / `unreachable!`

```rust
fn plan() -> i32 {
    todo!("等接口定下来再写") // panic: not yet implemented: 等接口定下来再写
}

fn legacy() -> i32 {
    unimplemented!() // panic: not implemented（"这个分支不打算实现"）
}

fn classify(n: u8) -> &'static str {
    match n % 2 {
        0 => "even",
        1 => "odd",
        _ => unreachable!("n % 2 只可能是 0 或 1"), // 告诉编译器与读者：这里不会到达
    }
}

fn main() {
    println!("{}", classify(7));
    let _ = (plan as fn() -> i32, legacy as fn() -> i32); // 不调用，只证明能通过类型检查
    // 输出: odd
}
```

`todo!()` 的价值：**让半成品代码通过编译**。它的类型是 `!`（never），可以出现在任何期望类型的位置。

## 3. 用调试器：lldb

### 3.1 先看本机有什么

```text
$ which rust-lldb rust-gdb lldb
/opt/homebrew/bin/rust-lldb
/opt/homebrew/bin/rust-gdb
/usr/bin/lldb
$ lldb --version
lldb-2100.0.17.203
$ rust-gdb --version
/opt/homebrew/bin/rust-gdb: line 23: exec: gdb: not found
```

结论：

| 工具 | 本机状态 | 说明 |
|---|---|---|
| `rust-lldb` | ✅ **可用** | Homebrew 的 Rust 带了这个包装脚本。它启动系统 `lldb`，并加载 Rust 的**美化打印器**（`lldb_lookup.py`、`lldb_commands`，位于 `$(rustc --print sysroot)/lib/rustlib/etc/`），让 `Vec`、`String`、`HashMap` 显示得像样。 |
| `lldb` | ✅ 可用 | Xcode 命令行工具自带。直接用也行，只是 `Vec`/`String` 会显示成原始指针结构。 |
| `rust-gdb` | ❌ 脚本存在，**没有 gdb** | `exec: gdb: not found`。macOS 上 gdb 需要代码签名，Apple Silicon 上基本不可用，**直接用 lldb**。 |

> 🔍 想不起名字时：Rust 调试器叫 **lldb / gdb**；包装脚本是 **rust-lldb / rust-gdb**；VS Code 里叫 **CodeLLDB**（扩展名 `vadimcn.vscode-lldb`）；Rust 的"美化打印器"叫 **pretty printers** / **natvis**（Windows）。

### 3.2 准备：带调试信息构建

dev 配置默认 `debug = true`，直接 `cargo build` 即可（本仓库根 `Cargo.toml` 的 `[profile.dev]` 也写了）。**不要在 release 里调试**，变量常显示 `<optimized out>`。

```text
cargo build -p lab --bin d05_lldb_playground
rust-lldb target/debug/d05_lldb_playground
```

（如果你设置了自己的 `CARGO_TARGET_DIR`，路径要换成它。）

### 3.3 一次真实的调试会话

靶子程序 `d05_lldb_playground` 的 `checkpoint()` 函数用了 `#[inline(never)]`，保证断点一定存在。命令（本机实测可用；下面是**真实输出**）：

```text
(lldb) breakpoint set -n checkpoint
Breakpoint 1: where = d05_lldb_playground`d05_lldb_playground::checkpoint + 40 at d05_lldb_playground.rs:37:5, address = 0x00000001000066b8
(lldb) run
Process 66240 launched: '.../debug/d05_lldb_playground' (arm64)
Process 66240 stopped
* thread #1, name = 'main', queue = 'com.apple.main-thread', stop reason = breakpoint 1.1
    frame #0: ... d05_lldb_playground::checkpoint(label="main", n=10) at d05_lldb_playground.rs:37:5
   36  	fn checkpoint(label: &str, n: usize) -> usize {
-> 37  	    println!("[checkpoint] {label}: n = {n}");
(lldb) bt
* frame #0: ... d05_lldb_playground::checkpoint(label="main", n=10) at d05_lldb_playground.rs:37:5
  frame #1: ... d05_lldb_playground::main at d05_lldb_playground.rs:62:17
  frame #2: ... <fn() as core::ops::function::FnOnce<()>>::call_once ...
  ...
(lldb) up
frame #1: ... d05_lldb_playground::main at d05_lldb_playground.rs:62:17
-> 62  	    let total = checkpoint("main", numbers.len() + scores.len() + events.len());
(lldb) frame variable numbers scores text
(alloc::vec::Vec<int, alloc::alloc::Global>) numbers = size=5 {
  [0] = 1
  [1] = 4
  [2] = 9
  [3] = 16
  [4] = 25
}
(std::collections::hash::map::HashMap<alloc::string::String, long, ...>) scores = size=2 {
  [0] = ("alice", 90)
  [1] = ("bob", 72)
}
(alloc::string::String) text = "你好 lldb" {
  [0] = '\xe4'
  [1] = '\xbd'
  [2] = '\xa0'
  ...
}
```

你得到的关键信息：

- `Vec` 显示为 `size=5 { [0] = ... }`，`HashMap` 显示为键值元组列表，`String` 显示为字符串**加**字节展开。这些都是 `rust-lldb` 的美化打印器的功劳；直接用裸 `lldb` 你会看到 `buf`、`len`、`cap`、`ptr` 的原始结构。
- 中文 `String` 的每个"字符"展开成 UTF-8 **字节**（`\xe4\xbd\xa0` 是"你"），这是字符串内部真实布局。
- 启动时会看到一行 `warning: This version of LLDB has no plugin for the language "rust"`，可忽略：Apple 的 lldb 没内置 Rust 语言插件，变量显示主要靠 DWARF + 美化打印脚本，能满足日常需求，复杂表达式求值（`expression`）受限。

> ⚠️ 坑：**在本机实测中，对 `Option<&str>`、`Vec<enum>` 这类变量使用 `frame variable`/`expression` 有时会卡住或抛出 Python 脚本异常**（我的一次实验里 lldb 进程挂起到超时）。遇到时：先 `frame variable` 单个简单变量；复杂类型直接 `dbg!` 打印或用 `fr v -R var` 看原始结构（`-R` 即 `--raw-output`，绕开美化打印器）。该现象的根因我没有查清 `[未验证]`。

### 3.4 lldb 常用命令速查

| 想做什么 | 命令（括号内为缩写） |
|---|---|
| 在函数上下断点 | `breakpoint set -n checkpoint`（`b checkpoint`） |
| 在文件:行下断点 | `breakpoint set -f d05_lldb_playground.rs -l 38`（`b d05_lldb_playground.rs:38`） |
| 条件断点 | `breakpoint set -n checkpoint -c 'n > 5'` |
| 列出/删除断点 | `breakpoint list` / `breakpoint delete 1` |
| 运行 / 带参数运行 | `run`（`r`） / `run -- arg1 arg2` |
| 继续 | `continue`（`c`） |
| 单步（越过函数） | `next`（`n`） |
| 单步（进入函数） | `step`（`s`） |
| 跳出当前函数 | `finish` |
| 查看调用栈 | `bt` |
| 切栈帧 | `up` / `down` / `frame select 1` |
| 查看局部变量 | `frame variable`（`fr v`） |
| 查看某个变量 | `frame variable numbers` / `p numbers` |
| 求值表达式 | `expression numbers.len()`（`e`）（Rust 支持有限） |
| 监视变量变化 | `watchpoint set variable x` |
| panic 时停下 | `breakpoint set -E rust` **或** `breakpoint set -n rust_panic` / `-n core::panicking::panic_fmt` |
| 退出 | `quit` |

> 🛠️ 社区实践：想在 **panic 发生的那一刻**停下来看局部变量？在 `rust-lldb` 里设 `breakpoint set -n rust_panic`（该符号名在不同版本里可能不同：`rust_panic`、`core::panicking::panic_fmt`、`rust_begin_unwind` 之一）。本机回溯里第 0 帧叫 `__rustc::rust_begin_unwind`，所以断点设 `rust_begin_unwind` 更靠谱 `[未验证：未实际在 panic 上断下过]`。

**批处理模式**（脚本化调试、CI、本章里用来取输出）：

```text
cat > /tmp/cmds.lldb <<'EOF'
breakpoint set -n checkpoint
run
up
frame variable numbers
EOF
rust-lldb -b -s /tmp/cmds.lldb target/debug/d05_lldb_playground
```

`-b` 批处理、`-s` 读命令文件。

### 3.5 VS Code 与 Xcode

- **VS Code**：装 `rust-analyzer` + `CodeLLDB` 两个扩展。rust-analyzer 会在 `main` 和每个 `#[test]` 上方显示 `▶ Run | Debug` 按钮，点 Debug 直接用 CodeLLDB 启动，断点、变量面板、条件断点、监视表达式都图形化。CodeLLDB 自带 Rust 美化打印器。
- **Xcode**：Xcode 不能直接打开 Cargo 项目，但可以用 *Debug → Attach to Process* 附加到一个**正在运行**的 Rust 进程，或者 *Product → Scheme → Edit Scheme → Run → Executable* 选择你编译出来的 `target/debug/xxx` 当作"可执行文件"启动并设断点（需要带 dSYM/调试信息）。适合你已经习惯 Xcode 调试界面的场景，但 Rust 类型显示会比 CodeLLDB 差。
- **命令行 + `lldb -p <pid>`**：附加到已经在跑的服务进程。macOS 对"附加其他进程"有权限限制（SIP/调试权限）；自己编译的进程通常可以。

> 🧠 对比：iOS 开发中你习惯的"断点 → 变量面板 → po 命令"，在 Rust 里对应 "断点 → `frame variable` → `p`/`e`"；没有 `po`，因为没有 `description` 协议，要用 `Debug`，所以**调试时 `dbg!`/`{:?}` 常比调试器更省事**。

## 4. 日志：`RUST_LOG`、`log`、`tracing`

### 4.1 为什么不用 `println!` 做日志

日志需要**级别**（error/warn/info/debug/trace）、**过滤**（只看某个模块）、**目的地**（stdout、文件、远程）、**结构化字段**。`println!` 都没有。

### 4.2 两个层次：门面（facade）与实现

- `log`：老牌门面 crate，提供宏 `error!`/`warn!`/`info!`/`debug!`/`trace!`，不负责输出。实现常用 `env_logger`（读 `RUST_LOG`）。
- `tracing`：现代的**结构化、带 span（时间跨度）**的诊断框架，tokio 生态的事实标准；`tracing-subscriber` 提供输出和过滤。`tracing` 兼容 `log`（`tracing-log`）。

```text
use tracing::{info, warn, instrument};

#[instrument]          // 自动开一个 span，记录函数参数
fn process_order(id: u32) {
    info!(count = 3, "订单已汇总");   // 结构化字段 count=3
}
```

### 4.3 本仓库的演示 `d05_tracing`

`cargo run -p lab-ext --bin d05_tracing`，实测输出：

```text
 INFO 程序启动
 WARN login{user="mallory"}: 未知用户
 INFO process_order{id=1 items=[10, 20, 30] total=60}: 订单已汇总 count=3
 INFO process_order{id=2 items=[60, 70] total=130}: 订单已汇总 count=2
ERROR process_order{id=2 items=[60, 70] total=130}: 金额超过上限 total=130
 INFO 手动 span{job="demo"}: 在手动 span 里
```

注意 `login{user="mallory"}:`——这是 `#[instrument]` 自动创建的 **span**，里面发出的事件自动带上 span 的字段，而且 `skip(secret)` 避免把没有实现 `Debug` 的敏感参数记录下来。`RUST_LOG=debug cargo run -p lab-ext --bin d05_tracing` 会多出 `debug!` 行。

> ⚠️ 坑：**`tracing-subscriber` 默认没有开 `env-filter` feature**。本仓库 `lab-ext` 依赖写的是 `tracing-subscriber = "0.3"`，所以 `use tracing_subscriber::EnvFilter` 会报 `E0432 no EnvFilter in the root（gated behind the env-filter feature）`——这是我写这个演示时真实踩到的。为此 `d05_tracing` 里手动读 `RUST_LOG`（只支持单个级别）。你自己的项目这样写：
>
> ```toml
> tracing-subscriber = { version = "0.3", features = ["env-filter"] }
> ```
>
> ```text
> tracing_subscriber::fmt()
>     .with_env_filter(EnvFilter::from_default_env())  // 读 RUST_LOG
>     .init();
> // RUST_LOG=my_crate=debug,hyper=warn,info   ← 按模块设置级别
> ```

`RUST_LOG` 语法：`target=level,target2=level2,default_level`，如 `RUST_LOG=warn,my_app::db=trace`。

> 🛠️ 社区实践：应用里装一次 subscriber；**库**只用 `tracing`/`log` 的宏，**绝不**自己装 subscriber（让应用决定输出）。异步代码尽量用 `tracing`：span 能跨 `.await` 保持上下文，`println!` 日志在并发里会乱序。更多见 [x03-community-crates.md](x03-community-crates.md)。

## 5. 测试里的输出：`--nocapture`

`cargo test` 默认**吞掉**测试里 `println!` 的输出（只在测试失败时显示）。

```text
cargo test -- --nocapture       # 不吞输出（多个测试输出会交错）
cargo test -- --show-output     # 通过的测试也显示它们的输出（测试结束后统一显示）
cargo test -- --test-threads=1  # 串行跑，输出不交错，也避免共享资源冲突
cargo test name_filter          # 只跑名字包含 name_filter 的测试
cargo test -- --ignored         # 只跑 #[ignore] 的测试
```

注意 `--` 之前是 cargo 的参数，之后是**测试程序**的参数。见 [ch11-testing.md](ch11-testing.md)。

## 6. 看宏展开：`cargo expand`

宏出错时，最有用的事是**看它展开成什么代码**。

```text
cargo install cargo-expand      # 一次性安装
cargo expand                    # 展开整个 crate
cargo expand some::module       # 只展开某个模块
```

> ⚠️ 坑：`cargo expand` 内部使用不稳定选项 `-Zunpretty=expanded`，需要 **nightly 工具链**（rustup 的 `cargo +nightly expand`）。**本机是 Homebrew 版 Rust，没有 nightly**，而且 `cargo-expand` 没有安装 `[未验证]`。

但有一个**本机验证过**的替代办法：设 `RUSTC_BOOTSTRAP=1` 让稳定版编译器接受不稳定标志。

```text
$ RUSTC_BOOTSTRAP=1 rustc --edition 2024 -Zunpretty=expanded m.rs
...
#[automatically_derived]
impl ::core::fmt::Debug for P {
    #[inline]
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        ::core::fmt::Formatter::debug_struct_field1_finish(f, "P", "x", &&self.x)
    }
}
#[automatically_derived]
impl ::core::clone::Clone for P {
    #[inline]
    fn clone(&self) -> P { P { x: ::core::clone::Clone::clone(&self.x) } }
}
fn main() {
    { ::std::io::_print(format_args!("{0:?}\n", P { x: 1 }.clone())); };
}
```

这是本机实测的真实输出：你看到 `#[derive(Debug, Clone)]` 和 `println!` 展开后的真实代码。在 Cargo 项目里：`RUSTC_BOOTSTRAP=1 cargo rustc --bin xxx -- -Zunpretty=expanded`。

> ⚠️ 坑：`RUSTC_BOOTSTRAP=1` 是编译器自己 bootstrap 用的**逃生口**，官方明确"不支持"。**只能拿来临时看展开**，别写进项目的构建脚本或 CI。

## 7. Miri 与 Sanitizer（进阶，需要 nightly）

### 7.1 Miri：Rust 的 UB 检测解释器

Miri 在**解释器**里执行你的 MIR，能发现 unsafe 代码里的**未定义行为**：越界访问、悬垂指针、数据竞争、未初始化内存、违反别名规则（Stacked/Tree Borrows）。

```text
rustup +nightly component add miri
cargo +nightly miri test
cargo +nightly miri run
```

- 慢（比原生慢几十到上百倍），不能做网络/FFI 的大多数系统调用。
- **`unsafe` 写得多就用它**；纯安全 Rust 不会有 UB，不需要。
- 本机状态：**没有 rustup，也没有 nightly，无法运行 miri** `[未验证]`。装 rustup 的注意事项见 [x07](x07-editions-and-new-features.md)。

### 7.2 Sanitizer

用 LLVM 的 AddressSanitizer / ThreadSanitizer / MemorySanitizer / LeakSanitizer：

```text
RUSTFLAGS="-Zsanitizer=address" cargo +nightly run --target aarch64-apple-darwin
RUSTFLAGS="-Zsanitizer=thread"  cargo +nightly run --target aarch64-apple-darwin -Zbuild-std
```

- 全部是 **nightly** 选项（`-Z`）；`thread` 通常还要 `-Zbuild-std`。
- 一般用于检查 unsafe/FFI；纯安全 Rust 基本不需要。
- 本机同样无法验证 `[未验证]`。

## 8. 静态检查：clippy 与 rustfmt

### 8.1 clippy

```text
cargo clippy                           # 默认：只报 correctness/suspicious/style/complexity/perf
cargo clippy -- -D warnings            # 把 warning 当错误（CI）
cargo clippy --fix                     # 自动修复能自动修的
cargo clippy --fix --allow-dirty       # 工作区有未提交改动也允许
cargo clippy --all-targets             # 连测试、示例、bench 一起检查
```

**Lint 分组**（clippy 把 lint 按类别和严格度分组）：

| 组 | 默认级别 | 说明 |
|---|---|---|
| `clippy::correctness` | **deny**（错误） | 几乎一定是 bug |
| `clippy::suspicious` | warn | 很可疑，可能是 bug |
| `clippy::style` | warn | 不地道的写法 |
| `clippy::complexity` | warn | 可以写得更简单 |
| `clippy::perf` | warn | 有更快的写法 |
| `clippy::pedantic` | allow | 更严格的风格；噪声较多，按需开启 |
| `clippy::restriction` | allow | 限制类（如禁用 `unwrap`、`dbg!`、`panic!`）；**不要整组开**，挑单个用 |
| `clippy::nursery` | allow | 还不稳定的新 lint |
| `clippy::cargo` | allow | `Cargo.toml` 的元数据检查 |

在 `Cargo.toml` 里统一配置（1.74 起的 `[lints]` 表）：

```toml
[lints.rust]
unsafe_code = "forbid"

[lints.clippy]
all = { level = "warn", priority = -1 }
pedantic = { level = "warn", priority = -1 }
unwrap_used = "warn"          # restriction 组里的单个 lint
dbg_macro = "warn"
module_name_repetitions = "allow"   # pedantic 里太吵的，单独关掉
```

工作区里让所有成员统一：根 `Cargo.toml` 写 `[workspace.lints.clippy]`，成员里写 `[lints] workspace = true`。

单个位置豁免：`#[allow(clippy::xxx)]`，优先写成 `#[expect(clippy::xxx, reason = "...")]`，不再触发时会提醒清理。

> 🛠️ 社区实践：**我写这几章的演示时 clippy 抓到的真实问题**（说明它确实有用）：
> - `clippy::needless_range_loop`：`for i in 0..v.len() { v[i] }` 应该用迭代器；
> - `clippy::useless_vec`：`vec![a, b]` 只用来遍历时，数组 `[a, b]` 就够了，省一次堆分配；
> - `clippy::overly_complex_bool_expr`/`assertions_on_constants`：`debug_assert!(1 + 1 == 3)` 恒假，被认为写法有问题（用 `black_box` 包一层绕开，见 `d05_overflow_and_sizes`）。
> - rustc 自身：`dead_code`——`#[derive(Debug)]` 的字段只被 `{:?}` 读取时，编译器**仍认为未使用**（derive 的 Debug 在死代码分析里被有意忽略）。

### 8.2 rustfmt

```text
cargo fmt                    # 格式化整个 crate / workspace
cargo fmt -- --check         # 只检查（CI），不通过则退出码非 0
rustfmt --edition 2024 x.rs  # 直接格式化某个文件
rustfmt --print-config current .   # 查看当前生效的配置
```

配置文件 `rustfmt.toml`（放仓库根）：

```toml
edition = "2024"
max_width = 100            # 默认 100
use_small_heuristics = "Default"   # "Max" 会把更多东西挤成一行
newline_style = "Unix"
# 以下是 nightly 才有的选项，stable 会忽略并警告：
# imports_granularity = "Crate"
# group_imports = "StdExternalCrate"
```

- `cargo fmt` 默认读最近的 `rustfmt.toml`/`.rustfmt.toml`。
- 稳定版 rustfmt 有一批**只在 nightly 可用**的选项（`imports_granularity`、`group_imports`、`wrap_comments`、`format_code_in_doc_comments` 等），写进配置 stable 会给出 "unstable features are only available in nightly" 警告但不会失败。
- `#[rustfmt::skip]`：对某个项/语句关掉格式化（比如手排的矩阵）。
- 版本说明：本机 `rustfmt 1.9.0`；2024 edition 引入新的 **style edition**（`style_edition = "2024"`）调整了排序等细节。

## 9. 一个"调试流程"小抄

遇到问题，按成本从低到高逐级升级：

```text
1. 读编译器/clippy 的完整错误（先读 help: 与 note:，别只看第一行）
2. cargo check 看类型错误（比 build 快，不生成可执行文件）
3. dbg!(&x) / eprintln!("{x:?}") 看值
4. RUST_BACKTRACE=1 看 panic 现场
5. 写一个最小测试 #[test]，cargo test -- --nocapture
6. tracing 打结构化日志（异步、多线程场景）
7. rust-lldb 设断点逐行看
8. unsafe 相关：cargo +nightly miri test
9. 性能问题：先测量（第二部分），别猜
```

---

# 第二部分：性能

## 10. 先测量，再优化

> 💡 小知识：Donald Knuth 的名言："过早优化是万恶之源"。完整的话是："我们应该忘掉 97% 的小效率，剩下关键的 3% 才值得优化。"关键是**找到那 3%**，靠的是测量不是直觉。

流程：**写对 → 在 `--release` 下测量 → 用 profiler 找热点 → 改 → 再测量 → 对比**。

### 10.1 debug 与 release 的差距（本机实测）

Rust 的"零成本抽象"只在**开了优化**时才成立。dev 配置（`opt-level = 0`）不做内联、不展开迭代器、保留所有溢出检查和 `debug_assert!`。

**实测 1**：一个纯计算程序（2M 元素 `map/sum` + 30 万次 Collatz 计算），用 `rustc -C opt-level=N` 编译，本机（Apple Silicon）：

| opt-level | 耗时 |
|---|---|
| 0（dev 默认） | **1.825 s** |
| 1 | 44.5 ms |
| 2 | 42.7 ms |
| 3（release 默认） | 43.5 ms |
| `s`（优化体积） | 42.7 ms |
| 3 + `-C overflow-checks=on` | **85.0 ms** |

结论：

- opt-level 0 → 1 是**悬崖式**的差距（约 41 倍）。1/2/3/s 在这个简单程序上差不多，复杂代码里 3 通常更快、`s` 更小。
- **溢出检查把这个程序的耗时翻了一倍**（43 → 85ms）——这是 debug 默认开启溢出检查、release 默认关闭的原因之一。想要 release 里保留检查：`[profile.release] overflow-checks = true`。

**实测 2**：`d05_timing_blackbox`（`cargo run` 和 `cargo run --release` 对比，同一台机器）：

| 项目 | debug | release | 倍数 |
|---|---|---|---|
| `for i in 0..len` 下标求和（200 万） | 12.72 ms | 436 µs | ≈29× |
| `iter().fold` | 6.76 ms | 303 µs | ≈22× |
| `iter().sum()` | 7.88 ms | 284 µs | ≈28× |
| `Vec` 遍历 50 万 | 1.91 ms | 49.9 µs | ≈38× |
| `LinkedList` 遍历 50 万 | 2.37 ms | 812 µs | ≈2.9× |
| `HashMap::new` 插入 20 万 | 81.6 ms | 3.62 ms | ≈23× |
| `HashMap::with_capacity` 插入 20 万 | 40.0 ms | 1.46 ms | ≈27× |
| `format!` 新建 10 万次 | 4.08 ms | 2.96 ms | ≈1.4× |
| 复用 `String` + `write!` 10 万次 | 5.96 ms | 1.16 ms | ≈5× |

从这张表读出的洞见：

1. **`Vec` 在 debug 里只比 `LinkedList` 快 1.2 倍，在 release 里快 16 倍**（49.9µs vs 812µs）。debug 构建会**掩盖**缓存局部性的差异——因为 debug 里其他开销大到压过了内存访问。**性能结论必须在 release 下得出。**
2. `format!` 这种"主要时间花在分配器和格式化库（已经优化过的标准库代码）"的操作，debug/release 差距小；复用缓冲区在 release 才显出优势（2.96 vs 1.16 ms）。
3. 预分配（`with_capacity`）在 `HashMap` 里 debug 下快约 2 倍（81.6→40.0 ms），release 下快约 2.5 倍（3.62→1.46 ms）。
4. 在 debug 下 `with_capacity` 的 `Vec` push 反而没比 `Vec::new` 快（17.2 vs 18.2 ms）：debug 里每次 `push` 的函数调用开销压过了重新分配的开销。release 下是 2.02 vs 1.13 ms，差距才出现。

> ⚠️ 坑：这些数字是**我这台机器、一次运行**的结果，有噪声（macOS 调度、电源状态、其它进程——我写这章时还有别的程序在同时编译）。严肃对比要多次运行取中位数，用 criterion（见 10.3）。

> 🧠 对比：Swift 的 `-Onone` / `-O` 差距类似；Xcode 里 Debug 配置慢是因为 `-Onone`，Release 才快。道理一样：**别拿 Debug 构建下结论**。

### 10.2 `black_box` 与 `Instant`：够用的微基准

```rust
use std::hint::black_box;
use std::time::Instant;

fn sum_to(n: u64) -> u64 {
    (1..=n).sum()
}

fn main() {
    let start = Instant::now();
    // black_box 告诉优化器："别假设你知道这个值/这个结果没用"
    let r = sum_to(black_box(1_000_000));
    black_box(r);
    let elapsed = start.elapsed();
    println!("结果={r} 耗时={elapsed:?}");
    // 输出: 结果=500000500000 耗时=（几十微秒到几毫秒，取决于构建配置）
}
```

为什么需要 `black_box`：优化器很聪明——如果输入是常量、结果没被使用，它可能把整个计算**直接算没**或**在编译期算好**，你测到的是 0 秒。`std::hint::black_box`（1.66 稳定）是"优化屏障"：编译器必须把它的参数/结果当作"可能被外部使用"。

微基准清单：

1. 一定在 `--release` 下测。
2. 输入用 `black_box(...)` 包起来，结果也要 `black_box(...)`（或打印）。
3. 预热（先跑一轮）、重复多次、取中位数/最小值。
4. 避免把"准备数据"的时间计入。
5. 不要信任单次测量；更不要拿微基准结论外推到整个程序。

### 10.3 criterion / divan：正规的基准测试

手写 `Instant` 适合"快速看一眼"。要可信的统计、回归对比，用基准框架：

| 工具 | 特点 |
|---|---|
| [`criterion`](https://crates.io/crates/criterion) | 老牌；统计分析（均值、标准差、置信区间）、与上次结果比较、HTML 报告 |
| [`divan`](https://crates.io/crates/divan) | 新一代；API 简洁（`#[divan::bench]`），编译更快 |
| 内置 `#[bench]` | **不稳定**，且 1.88 起彻底去稳定化，别用 |

典型 criterion 用法（需要 `benches/xxx.rs` 且 `[[bench]] harness = false`；以下是描述性代码，本仓库未添加这个依赖 `[未验证]`）：

```toml
# Cargo.toml
[dev-dependencies]
criterion = "0.5"

[[bench]]
name = "my_bench"
harness = false
```

```text
// benches/my_bench.rs
use criterion::{black_box, criterion_group, criterion_main, Criterion};

fn bench_sum(c: &mut Criterion) {
    c.bench_function("sum_1e6", |b| b.iter(|| (1..=black_box(1_000_000u64)).sum::<u64>()));
}
criterion_group!(benches, bench_sum);
criterion_main!(benches);
```

运行：`cargo bench`。

### 10.4 profile 配置：Cargo 的"优化旋钮"

`Cargo.toml` 的 `[profile.*]` 节（工作区根里设置才生效）：

| 键 | 默认（dev / release） | 作用 |
|---|---|---|
| `opt-level` | 0 / 3 | 优化级别：`0`、`1`、`2`、`3`、`"s"`（体积）、`"z"`（更小） |
| `debug` | true / false | 调试信息：`true`、`false`、`"line-tables-only"`（只有行号，够回溯/profiler 用）、`"limited"` |
| `debug-assertions` | true / false | 是否开 `debug_assert!`、`cfg!(debug_assertions)` |
| `overflow-checks` | true / false | 整数溢出检查 |
| `lto` | false / false | 链接时优化：`false`（仅本 crate 内）、`"thin"`、`true`/`"fat"`、`"off"` |
| `codegen-units` | 256 / 16 | 并行编译单元数；越小优化越好、编译越慢 |
| `panic` | "unwind" / "unwind" | `"abort"`：panic 直接终止；二进制更小，但无 `catch_unwind`、无展开清理 |
| `incremental` | true / false | 增量编译 |
| `strip` | "none" / ("debuginfo" 当 `debug=false`) | `"symbols"` / `true` 去掉符号表（体积大减，回溯没名字） |
| `rpath`、`split-debuginfo` | | 进阶 |

> 以上默认值取自 Cargo 文档；其中 `strip` 在 release 的默认行为我没在本机验证 `[未验证]`。

**推荐：最大性能/最小体积的 release**：

```toml
[profile.release]
opt-level = 3
lto = "fat"          # 或 "thin"：编译时间折中
codegen-units = 1    # 更好的跨函数优化
panic = "abort"      # 没有展开表，更小更快
strip = true         # 去符号
```

> 注意：用了 `panic = "abort"` 后，测试里的 `#[should_panic]` 在 `cargo test` 不受影响（test profile 继承 dev），但依赖 `catch_unwind` 的库（线程池保护、一些框架）会失效。

**本机实测**：一个"hello world"，`rustc` 不同选项下的二进制大小（`println!` 本身引入了大量标准库代码，所以绝对值看起来很大）：

```text
rustc --edition 2024 hello.rs                                       → 431,992 字节
rustc --edition 2024 -O hello.rs                                    → 431,432 字节
rustc -C opt-level=3 -C panic=abort -C strip=symbols -C lto=fat ... → 302,416 字节
```

`panic=abort` + `strip` + LTO 把体积降了约 30%。更小的做法见 [min-sized-rust](https://github.com/johnthagen/min-sized-rust)。

**自定义 profile**（1.57 起）：

```toml
[profile.profiling]
inherits = "release"
debug = true         # 保留符号给 flamegraph / Instruments
strip = "none"
```

`cargo build --profile profiling` 使用它，产物在 `target/profiling/`。

**给依赖单独优化**（让 dev 构建里"依赖是优化的，自己的代码是不优化的"，兼顾调试体验与运行速度）：

```toml
[profile.dev.package."*"]
opt-level = 3        # 所有依赖（不含工作区成员）用 O3

[profile.dev.package.image]   # 或只针对某个依赖
opt-level = 3
```

## 11. 写出更快代码的常见手段

### 11.1 边界检查与迭代器

`v[i]` 每次都检查 `i < v.len()`；优化器能在**能证明安全**时消掉检查。让它更容易证明：

```rust
fn sum_indexed(v: &[u64]) -> u64 {
    let mut s = 0u64;
    for i in 0..v.len() {
        s = s.wrapping_add(v[i]); // 通常能被消掉，但依赖优化器
    }
    s
}

fn sum_iter(v: &[u64]) -> u64 {
    v.iter().fold(0u64, |a, &b| a.wrapping_add(b)) // 没有下标，天然无边界检查
}

fn dot(a: &[f64], b: &[f64]) -> f64 {
    // 先把两个切片裁成同样长度：编译器知道之后的循环里下标一定合法
    let n = a.len().min(b.len());
    let (a, b) = (&a[..n], &b[..n]);
    let mut s = 0.0;
    for i in 0..n {
        s += a[i] * b[i];
    }
    s
}

fn main() {
    let v: Vec<u64> = (1..=10).collect();
    println!("{} {}", sum_indexed(&v), sum_iter(&v));
    println!("{}", dot(&[1.0, 2.0, 3.0], &[4.0, 5.0, 6.0]));
    // 输出: 55 55
    //       32
}
```

- **优先用迭代器**（`iter().map().sum()`、`zip`、`windows`、`chunks`）：没有下标就没有边界检查；而且不比手写循环慢——本机 release 实测 `iter().sum()` 284µs 对 `for i in 0..len` 的 436µs（见 10.1 的表）。
- clippy 的 `needless_range_loop` 会指出能改成迭代器的下标循环。
- 必须用下标时：**循环前先 `assert!(i_max < v.len())` 或裁切片**，帮优化器证明。
- 热点路径上，确认过边界一定合法后才考虑 `get_unchecked`（`unsafe`）；先测量，90% 的情况不需要。

### 11.2 避免不必要的分配

分配器调用（`malloc`）是最常见的隐形开销。

```rust
use std::borrow::Cow;

// 1. 预先知道大小就 with_capacity：避免多次扩容 + 拷贝
fn squares(n: usize) -> Vec<usize> {
    let mut v = Vec::with_capacity(n);
    for i in 0..n {
        v.push(i * i);
    }
    v
}

// 2. 参数用 &str / &[T] 而不是 String / Vec<T>：调用者不必为了传参而分配
fn count_a(s: &str) -> usize {
    s.chars().filter(|&c| c == 'a').count()
}

// 3. Cow：大多数情况不用改动就借用，只有真的需要修改才分配
fn normalize(input: &str) -> Cow<'_, str> {
    if input.contains(' ') {
        Cow::Owned(input.replace(' ', "_")) // 需要改动：分配
    } else {
        Cow::Borrowed(input) // 不需要改动：零分配
    }
}

// 4. 复用缓冲区：循环里 clear() 而不是每次 String::new()
fn render_all(items: &[u32]) -> usize {
    use std::fmt::Write;
    let mut buf = String::with_capacity(32);
    let mut total = 0;
    for i in items {
        buf.clear();
        write!(buf, "item-{i}").unwrap();
        total += buf.len();
    }
    total
}

fn main() {
    println!("{}", squares(5).len());
    println!("{}", count_a("banana"));
    println!("{} {}", normalize("a b"), normalize("ab"));
    println!("{}", render_all(&[1, 22, 333]));
    // 输出: 5
    //       3
    //       a_b ab
    //       19
}
```

要点：

- **`clone` 是代码"气味"（clone smell）**：为了让借用检查器闭嘴而 `.clone()` 是常见的新手做法。遇到时先问：能不能改成借用？能不能调整所有权结构？循环里的 `.clone()` 尤其要警惕。clippy 有 `redundant_clone`（nursery）、`clone_on_ref_ptr`（restriction，对 `Rc`/`Arc` 要求写 `Rc::clone(&x)`）。
- **`&str` vs `String`**：函数只读文本就收 `&str`；需要保存才收 `String`（或 `impl Into<String>`）。
- **`Vec<u8>` vs `String`**：处理的是字节/二进制/不保证 UTF-8（网络协议、文件原始内容）就用 `Vec<u8>` / `&[u8]`（`bytes` crate 的 `Bytes` 更适合零拷贝共享）。`String` 每次修改都要保证是合法 UTF-8，且按字符索引不是 O(1)。
- **`SmallVec` / `ArrayVec` / `tinyvec`**：小集合放栈上，超过容量才上堆。适合"通常只有 1~4 个元素"的字段（`smallvec` crate，见 [x03-community-crates.md](x03-community-crates.md)）。
- **`Box<[T]>` / `Rc<str>` / `Arc<str>`**：只读且不需要增长的数据，比 `Vec`/`String` 少一个 `capacity` 字段（16 字节 vs 24 字节，见第 12 节）。
- `String::from_utf8_lossy`、`str::to_owned` 等返回 `Cow` 或新分配，了解哪些会分配。

### 11.3 哈希：默认 SipHash 偏慢

`HashMap` 默认用 **SipHash-1-3**：抗 HashDoS 攻击（不会被恶意构造的键拖垮），代价是对小整数键等场景较慢。如果键**不来自不可信输入**，可以换更快的哈希器：

| crate | 特点 |
|---|---|
| `rustc-hash`（`FxHashMap`） | rustc 自己用的，极快，适合整数/短键，不抗攻击 |
| `ahash` | 速度快、有一定抗攻击能力，`hashbrown` 默认使用 |
| `foldhash` | 新一代，`hashbrown` 较新版本默认 |

```text
use rustc_hash::FxHashMap;
let mut m: FxHashMap<u32, u32> = FxHashMap::default();
```

（以上为描述性代码，本仓库未添加 `rustc-hash` 依赖，未运行 `[未验证]`。）另外，本机实测 `HashMap::with_capacity` 在 release 里把 20 万次插入从 3.62 ms 降到 1.46 ms，**预分配往往比换哈希器收益更大、更无风险**。

### 11.4 缓存局部性：数据布局比算法常数更重要

现代 CPU 访问**连续内存**比"指针追逐"快一个数量级（缓存预取）。

- **`Vec` vs `LinkedList`**：本机实测 release 下遍历 50 万个 `u64`：`Vec` 49.9 µs，`LinkedList` 812 µs（**16 倍差距**）。链表每个节点单独分配，节点相互指向，缓存不友好。**Rust 标准库文档本身就说"几乎总是应该用 `Vec` 或 `VecDeque`"。**
- **数组结构体（AoS）vs 结构体数组（SoA）**：

```rust
// AoS：每个粒子的 x,y,mass,id 挨在一起
struct ParticleAoS {
    x: f32,
    y: f32,
    mass: f32,
    id: u32,
}

// SoA：每个字段单独一个数组；只扫 x 时，不会把 y/mass/id 一起读进缓存
struct ParticlesSoA {
    x: Vec<f32>,
    y: Vec<f32>,
    mass: Vec<f32>,
    id: Vec<u32>,
}

fn sum_x_aos(ps: &[ParticleAoS]) -> f32 {
    ps.iter().map(|p| p.x).sum()
}

fn sum_x_soa(ps: &ParticlesSoA) -> f32 {
    ps.x.iter().sum()
}

fn main() {
    let aos = vec![ParticleAoS { x: 1.0, y: 2.0, mass: 3.0, id: 1 }, ParticleAoS { x: 4.0, y: 5.0, mass: 6.0, id: 2 }];
    let soa = ParticlesSoA { x: vec![1.0, 4.0], y: vec![2.0, 5.0], mass: vec![3.0, 6.0], id: vec![1, 2] };
    let _ = (&aos[0].y, &aos[0].mass, &aos[0].id, &soa.y, &soa.mass, &soa.id);
    println!("{} {}", sum_x_aos(&aos), sum_x_soa(&soa));
    // 输出: 5 5
}
```

SoA 在"批量处理单个字段"（物理模拟、ECS 游戏引擎、列式数据库）时更快，且更容易被 SIMD 向量化。这是一种布局取舍，**先测量**。

- **小结构体与字段顺序**：Rust 默认可以**重排字段**以减少内存填充（padding）。本机实测：`struct{u8,u32,u8}` 大小 **8**，同样字段 `#[repr(C)]` 是 **12**（见第 12 节）。想让布局稳定（FFI）才加 `#[repr(C)]`。
- **枚举大小由最大变体决定**：一个大变体会拖累所有值；把大变体 `Box` 起来（clippy `large_enum_variant` 会提醒）。

### 11.5 `#[inline]` 与内联

- 同一 crate 内，编译器自己决定是否内联，通常不用管。
- **泛型函数**自动跨 crate 内联（单态化后代码在使用者 crate 里生成）。
- **非泛型的小函数**要被**别的 crate**内联，需要标 `#[inline]`（否则只能通过链接调用，除非开了 LTO）。库作者给小而热的公开函数标 `#[inline]` 是常识。
- `#[inline(always)]`：强制（但不保证）；`#[inline(never)]`：禁止。演示里 `checkpoint` 标了 `#[inline(never)]`，**好让调试器和性能分析器能看到这个函数**。
- 别滥用 `#[inline(always)]`：代码膨胀会拖慢指令缓存。**先 profile**。
- `#[cold]` 标记不常走的路径（错误处理分支），帮助分支预测与布局；1.95 起稳定了 `core::hint::cold_path()`。

### 11.6 debug 构建里"看不见的差异"

同一份代码，debug 与 release 的**行为**也可能不同（不只是速度），这是真实 bug 来源：

| 差异 | debug | release |
|---|---|---|
| 整数溢出 | **panic**（`attempt to add with overflow`） | **回绕**（静默） |
| `debug_assert!` | 检查 | **不检查** |
| `cfg!(debug_assertions)` | true | false |
| 数组越界 | panic | **仍然 panic**（边界检查在两种构建里都有） |
| 未初始化/UB | 可能"碰巧能跑" | 优化后"未定义行为"才暴露 |

本机实测 `d05_overflow_and_sizes`（debug）：

```text
当前构建：debug
  250u8 + 10 panic 了（debug：attempt to add with overflow）
  checked_add    = None
  wrapping_add   = 4
  saturating_add = 255
  overflowing_add= (4, true)
  debug_assert 失败是否触发 panic: true
```

`--release` 下：

```text
当前构建：release
  250u8 + 10 = 4（release：静默回绕）
  ...
  debug_assert 失败是否触发 panic: false
```

**所以：需要确定的溢出行为时，永远显式写 `checked_*` / `wrapping_*` / `saturating_*` / `overflowing_*`，别依赖构建模式。** 哈希、校验和、随机数用 `wrapping_*`；需要报错的算术用 `checked_*`。

## 12. 内存布局：`size_of` / `align_of` 一览

`std::mem::size_of::<T>()` 和 `align_of::<T>()`。本机（64 位 Apple Silicon）实测，来自 `d05_overflow_and_sizes`：

**基本类型**

| 类型 | size | align |
|---|---|---|
| `u8` / `bool` | 1 | 1 |
| `i32` / `char` | 4 | 4 |
| `u64` / `f64` / `usize` | 8 | 8 |
| `u128` | 16 | 16 |
| `()` | **0** | 1 |

**指针与胖指针**

| 类型 | size | 说明 |
|---|---|---|
| `&u8`、`Box<i32>`、`Rc<i32>` | 8 | 瘦指针 |
| `&str`、`&[i32]` | **16** | 胖指针 = 指针 + 长度 |
| `&dyn Debug`、`Box<dyn Fn()>` | **16** | 胖指针 = 数据指针 + vtable 指针 |

**堆上容器的"栈上部分"**

| 类型 | size |
|---|---|
| `String`、`Vec<T>` | 24（指针 + 容量 + 长度） |
| `HashMap<u8, u8>` | 48 |

**空指针优化（niche optimization）**——"没用到的位模式"拿来表示 `None`：

| 类型 | size | 说明 |
|---|---|---|
| `Option<u8>` | 2 | u8 的 256 种值都有效，必须多一个字节存"有没有值" |
| `Option<u32>` | 8 | 同上，因对齐变成 8 |
| `Option<&u8>` | **8** | 引用不能为 null，用 null 表示 `None`，**零额外开销** |
| `Option<Box<i32>>` | **8** | 同上 |
| `Option<NonZeroU32>` | **4** | 0 不是合法值，用 0 表示 `None` |
| `Option<String>` | 24 | `String` 里的指针不会是 null，用它的空位表示 `None` |
| `Option<Option<bool>>` | **1** | `bool` 只用 0/1，剩下的 2、3 表示两层 `None` |

**字段重排与枚举**

| 类型 | size | align |
|---|---|---|
| `struct { a: u8, b: u32, c: u8 }`（默认布局） | **8** | 4 |
| 同样字段 `#[repr(C)]` | **12** | 4 |
| `enum Shape { Circle(f64), Rect(f64, f64), Unit }` | **24** | 8（最大变体 16 字节 + 判别式，对齐到 8） |
| `Result<u8, ()>` | 2 | 1 |

> 💡 小知识：`Option<Box<T>>` 与 `Box<T>` 同样大，这是 Rust 里"用 `Option` 表示可空指针"**没有性能惩罚**的原因。Swift 的 `Optional<AnyObject>` 也有类似优化；对应 C 里的 `T*` 可空。

> 🧠 对比：`&str` 是 16 字节（ptr+len），C 的 `char*` 是 8 字节但需要靠 `\0` 找长度；Swift 的 `String` 是 16 字节（小字符串内联优化）；Go 的 `string` 也是 16 字节。

## 13. 性能分析：profiler

先说原则：**不要猜哪里慢，要看 profiler 说哪里慢。**

### 13.1 用 release + 调试信息 构建

```toml
[profile.release]
debug = "line-tables-only"   # 保留行号，不影响优化，profiler 能显示函数名/行号
```

或用上面的自定义 `profiling` profile。

### 13.2 macOS 上的选择

| 工具 | 命令/用法 | 本机状态 |
|---|---|---|
| **Instruments**（Xcode 自带） | GUI：Xcode → Open Developer Tool → Instruments → *Time Profiler*；命令行：`xcrun xctrace record --template 'Time Profiler' --launch -- ./target/release/xxx` | ✅ `xctrace` 存在，模板列表里有 `Time Profiler`（本机 `xcrun xctrace list templates` 验证）；没有实际录制 `[未验证]` |
| **samply** | `cargo install samply` → `samply record ./target/release/xxx`，自动打开 Firefox Profiler 的火焰图界面；macOS 首次需 `samply setup` 做代码签名 | 未安装 `[未验证]` |
| **cargo flamegraph** | `cargo install flamegraph` → `cargo flamegraph --bin xxx`，输出 `flamegraph.svg`。macOS 底层用 `dtrace`，**需要 sudo** | 未安装 `[未验证]`；`dtrace` 存在 |
| `perf` | Linux 专用 | 不适用 |

**火焰图怎么读**：横轴是**占用时间的比例**（不是时间顺序），越宽越耗时；纵轴是调用栈深度，上层被下层调用（或反过来，看工具）。**找最宽的"平顶"**——那是自身耗时多的函数。

> 🛠️ 社区实践：macOS 上最省事的组合是 **samply**（`cargo install` 之后一条命令，网页界面好用）。要看内存分配用 Instruments 的 *Allocations* 模板，或在代码里用 `dhat`（`dhat-rs` crate）。

### 13.3 其它分析工具

- `cargo bloat --release --crates`（`cargo install cargo-bloat`）：看**二进制体积**由哪些函数/crate 占据。
- `cargo llvm-lines`：看每个泛型函数被单态化了多少份 LLVM IR（编译慢、体积大的元凶）。
- `cargo build --timings`：生成 HTML 编译时间图，看哪个 crate 拖慢构建（本机实测可生成 `target/cargo-timings/*.html`）。
- `cargo tree -d`：找重复依赖版本（多版本同时编译 → 慢、体积大）。
- `cargo udeps`（nightly）/ `cargo machete`：找没用到的依赖。

## 14. 缩短编译时间

Rust 编译慢是真问题，但有一堆可用手段，按投入产出排序：

1. **日常用 `cargo check`**，不要每次 `cargo build`。`check` 只做类型检查和借用检查，**不生成机器码**（不跑 LLVM），通常快好几倍。VS Code 的 rust-analyzer 默认就是 `check`。
   > 我想在本机量化 `check` vs `build`，但机器上有别的程序同时在编译，数字波动太大（同一个小程序 check 67 秒、build 28 秒，显然受争用污染），所以**这里不给具体数字** `[未验证]`；趋势是 `check` 明显更快。
2. **dev 配置里给依赖开优化**（`[profile.dev.package."*"] opt-level = 3`），你的代码不优化（编译快），依赖优化（运行快）。依赖只编译一次。
3. **拆分工作区**：把大 crate 拆成多个 crate，改动只重编译受影响的部分，且可并行编译。这也是本仓库用 `lab` / `lab-ext` 分开的原因（`lab` 只依赖标准库，编译很快）。
4. **减少依赖和 features**：`default-features = false` 只开需要的 features；`tokio = { features = ["full"] }` 很方便但很重，只开用到的（`rt-multi-thread`、`macros`、`net`……）。
5. **换更快的链接器**：Linux 上 `mold`、`lld`。**macOS 上 `mold` 不适用**（作者的 macOS 版 `sold` 是商业产品）；Apple 自己的新链接器（Xcode 15+ 的 `ld_prime`）已经比以前快很多，通常不用换。
6. **sccache**：缓存编译产物，对 CI、频繁 `cargo clean` 的场景有用。`brew install sccache`，设 `RUSTC_WRAPPER=sccache`（本机未安装 `[未验证]`）。
7. **共享 target 目录**：`CARGO_TARGET_DIR=~/.cargo-target` 让多个项目复用同一份依赖编译缓存（注意项目间 feature 不同会互相覆盖）。本章的并行协作就是给每个任务分配独立的 `CARGO_TARGET_DIR` 避免锁争用。
8. `[profile.dev] debug = "line-tables-only"` 或 `debug = 0`：调试信息占编译和链接时间很多。
9. 增量编译默认已开（dev）；release 默认关，需要时 `CARGO_INCREMENTAL=1`。
10. nightly 才有：并行前端 `-Zthreads=8`、Cranelift 后端 `-Zcodegen-backend=cranelift`（debug 构建更快）。

> ⚠️ 坑：**`cargo clean` 之后第一次构建慢是正常的**（所有依赖重编）。`target/` 目录会变得很大（几个 GB），定期清理但别每天清。

## 15. 一个性能分析 checklist

```text
□ 是在 --release 下测的吗？
□ 测量的是我关心的真实场景/数据规模吗？
□ 有 profiler 数据（flamegraph / Instruments）证明瓶颈位置吗？
□ 瓶颈是算法（O(n²)）、分配（malloc）、I/O（等待）、锁争用、还是缓存未命中？
□ 改完后再测，数字真的变好了吗？（有回归基准吗？）
□ 改动带来的复杂度/可读性代价值得吗？
```

大部分"Rust 程序慢"的真实原因：**在 debug 构建里测的**、**循环里 clone/分配**、**用了 `LinkedList`/`Rc<RefCell>` 的指针追逐**、**锁粒度太粗**、**阻塞 I/O 占住异步运行时线程**。

## 速查表

| 想做什么 | 写法/关键字 | 见哪一节 |
|---|---|---|
| 看 panic 回溯 | `RUST_BACKTRACE=1`（`full` 更详细） | 1.2 |
| 在代码里拿回溯 | `std::backtrace::Backtrace::force_capture()` | 1.3 |
| 自定义 panic 行为 | `std::panic::set_hook` | 1.4 |
| 看某个表达式的值 | `dbg!(&x)` | 2.1 |
| 美化打印 | `{:#?}` | 2.2 |
| 占位未实现 | `todo!()` / `unimplemented!()` | 2.3 |
| 命令行调试器 | `rust-lldb target/debug/xxx` | 3.3 |
| 在函数/行设断点 | `b func` / `b file.rs:38` | 3.4 |
| 看 `Vec`/`HashMap`/`String` 内容 | `frame variable x`（在 rust-lldb 里） | 3.3 |
| 按环境变量过滤日志 | `RUST_LOG=debug` + `EnvFilter`（需 `env-filter` feature） | 4.3 |
| 测试里看 println | `cargo test -- --nocapture` | 5 |
| 看宏展开 | `RUSTC_BOOTSTRAP=1 rustc -Zunpretty=expanded` / `cargo expand` | 6 |
| 检查 unsafe UB | `cargo +nightly miri test` | 7.1 |
| 静态检查 | `cargo clippy`；`cargo clippy -- -D warnings` | 8.1 |
| 统一格式化 | `cargo fmt`；`rustfmt.toml` | 8.2 |
| 防止优化器抹掉测量 | `std::hint::black_box` | 10.2 |
| 严肃基准 | `criterion` / `divan` | 10.3 |
| 最大化运行速度 | `[profile.release] lto="fat", codegen-units=1, panic="abort"` | 10.4 |
| 依赖在 dev 里也优化 | `[profile.dev.package."*"] opt-level = 3` | 10.4 |
| 避免多次扩容 | `Vec::with_capacity` / `HashMap::with_capacity` | 11.2 |
| 能借用就不分配 | 参数用 `&str` / `Cow` | 11.2 |
| 加快哈希 | `FxHashMap` / `ahash`（非不可信输入） | 11.3 |
| 查看类型大小 | `size_of::<T>()` / `align_of::<T>()` | 12 |
| 性能剖析 | Instruments / samply / flamegraph | 13 |
| 缩短编译 | `cargo check`、拆 crate、少 features | 14 |

## 常见编译错误

| 错误码 | 含义 | 最小触发 | 修复 |
|---|---|---|---|
| E0382 | 值已被 move（常见于 `dbg!(v)` 之后再用 `v`） | `let v = vec![1]; dbg!(v); println!("{v:?}");` | `dbg!(&v)` |
| E0277 | 没实现 `Debug`，不能用 `{:?}` / `dbg!` | `struct S; println!("{:?}", S);` | `#[derive(Debug)]` |
| E0432 | 导入不存在（feature 没开） | `use tracing_subscriber::EnvFilter;` 但没开 `env-filter` | `features = ["env-filter"]` |
| E0599 | 方法不存在（`write!` 到 `String` 需要 `fmt::Write`） | `write!(s, "x")` 没 `use std::fmt::Write` | `use std::fmt::Write;` |
| E0184 | `Copy` 与 `Drop` 不能同时实现 | `#[derive(Clone, Copy)] struct A; impl Drop for A {...}` | 去掉 `Copy` |
| E0106 | 返回引用缺生命周期 | `fn f(a:&str,b:&str)->&str` | 写 `<'a>` |
| `#![feature]` 相关 E0554 | 稳定版用 nightly 特性 | `#![feature(...)]` | 换 nightly 或别用 |
| `error: could not compile ... (overflowing_literals)` | 字面量溢出，deny 级 lint | `let x: u8 = 256;` | 改值或类型 |

> 把一段会 panic 的代码跑出来看是调试的日常，不属于"编译错误"。下面是真实的 `E0277` 示例：

```rust,compile_fail,E0277
struct S;
fn main() {
    println!("{:?}", S);
}
```

```text
error[E0277]: `S` doesn't implement `Debug`
 --> src/main.rs:3:22
  |
3 |     println!("{:?}", S);
  |                      ^ `S` cannot be formatted using `{:?}`
  |
  = help: the trait `Debug` is not implemented for `S`
  = note: add `#[derive(Debug)]` to `S` or manually `impl Debug for S`
```

（上面这段 `text` 是按 rustc 输出的格式整理；你的版本输出会略有不同。）

## 动手实验

1. `cargo run -p lab --bin d05_dbg_and_panic`，再 `RUST_BACKTRACE=1 cargo run -p lab --bin d05_dbg_and_panic`：对比 panic 信息的差别。
2. 在 `d05_dbg_and_panic.rs` 里，把 `dbg!(a * 2)` 改成 `dbg!(v)` 其中 `v` 是个 `Vec`，之后再使用 `v`，看 E0382。
3. `cargo run -p lab --bin d05_drop_trace`：预测每一行的销毁顺序，再对照输出。把 `let _ = Noisy::new("下划线")` 改成 `let _x = ...`，看销毁时机变化。
4. `cargo run -p lab --bin d05_timing_blackbox` 对比 `cargo run --release -p lab --bin d05_timing_blackbox`，填一张自己机器的"debug/release 倍数表"，尤其看 `Vec` vs `LinkedList` 的倍数变化。
5. 删掉 `d05_timing_blackbox` 里某处 `black_box(...)`，在 release 下重跑，看耗时是否骤降到接近 0。
6. `cargo run -p lab --bin d05_overflow_and_sizes` 与 `--release` 版本对比；把 `Shape` 枚举加一个 `[u8; 100]` 变体，观察 `size_of::<Shape>()`。
7. `cargo build -p lab --bin d05_lldb_playground`，然后 `rust-lldb target/debug/d05_lldb_playground`，设断点 `b checkpoint`、`run`、`up`、`frame variable numbers scores text`，用 `bt` 看栈。
8. `cargo run -p lab-ext --bin d05_tracing` 与 `RUST_LOG=debug cargo run -p lab-ext --bin d05_tracing`：对比输出；然后试试把 `skip(secret)` 去掉，读 E0277。
9. （可选）`cargo build --timings -p lab --bin c21_job_boxing`，在浏览器里打开 `target/cargo-timings/cargo-timing.html`。

## 自测题

1. 回溯里应该从哪一帧开始看？

   <details><summary>答案</summary>从第 0 帧往下，跳过标准库的 panic 机制帧（`rust_begin_unwind`、`panic_fmt`、`unwrap_failed`），找到第一个属于你 crate 的帧。</details>

2. `dbg!(x)` 与 `println!("{:?}", x)` 有什么区别？

   <details><summary>答案</summary>`dbg!` 输出到 stderr，带文件行号和表达式文本，使用 `{:#?}` 美化格式，并且**返回值**（拿走并还回所有权）；`println!` 输出到 stdout，只借用。</details>

3. 本机为什么 `rust-gdb` 不能用？应该用什么？

   <details><summary>答案</summary>`rust-gdb` 只是一个包装脚本，需要系统里有 `gdb`；本机没有（且 macOS Apple Silicon 上 gdb 基本不可用）。用 `rust-lldb`。</details>

4. 为什么性能结论必须在 release 下得出？举本章的实测例子。

   <details><summary>答案</summary>debug 不优化、不内联，开销结构完全不同。本机实测 `Vec` 遍历 vs `LinkedList`：debug 下只差 1.2 倍，release 下差 16 倍。</details>

5. `black_box` 解决什么问题？

   <details><summary>答案</summary>防止优化器把"结果没被使用或输入是常量"的计算直接删掉或在编译期算好，导致测出 0 耗时。</details>

6. 整数溢出在 debug 与 release 下的默认行为？怎么写出与构建模式无关的代码？

   <details><summary>答案</summary>debug panic，release 回绕。用 `checked_*` / `wrapping_*` / `saturating_*` / `overflowing_*` 显式指定。</details>

7. `Option<Box<T>>` 的大小是多少？为什么？

   <details><summary>答案</summary>8 字节（64 位平台），与 `Box<T>` 相同：`Box` 不会是 null，用 null 位模式表示 `None`（niche 优化）。</details>

8. `tracing-subscriber` 的 `EnvFilter` 为什么有时 `use` 不到？

   <details><summary>答案</summary>它在 `env-filter` feature 后面，默认没开。`Cargo.toml` 里写 `features = ["env-filter"]`。</details>

9. `cargo check` 为什么比 `cargo build` 快？

   <details><summary>答案</summary>`check` 只做解析、类型检查、借用检查，不生成机器码（不跑 LLVM 后端和链接）。</details>

10. `panic = "abort"` 的代价是什么？

    <details><summary>答案</summary>没有栈展开：局部变量的 `Drop` 不会在 panic 时执行，`catch_unwind` 无效，进程直接终止；换来的是二进制更小、略快。</details>

## 关键词索引

- `#[inline]` / `#[inline(never)]` / `#[cold]` → 11.5
- `#[track_caller]` → 1.1
- `align_of` / `size_of` → 12
- `black_box` → 10.2
- `Backtrace` → 1.3
- `catch_unwind` → 1.4
- `codegen-units` → 10.4
- `Cow` → 11.2
- `criterion` / `divan` → 10.3
- `dbg!` → 2.1
- `debug_assert!` → 11.6
- `dhat` → 13.2
- `EnvFilter` / `RUST_LOG` → 4.3
- `flamegraph` → 13.2
- `FxHashMap` / `ahash` → 11.3
- `Instant` → 10.2
- `Instruments` / `xctrace` → 13.2
- `lto` → 10.4
- `miri` → 7.1
- `opt-level` → 10.1、10.4
- `overflow-checks` → 10.1
- `panic = "abort"` → 10.4
- `RUST_BACKTRACE` → 1.2
- `rust-lldb` / `rust-gdb` → 3
- `rustfmt.toml` → 8.2
- `RUSTC_BOOTSTRAP` → 6
- `samply` → 13.2
- `SmallVec` → 11.2
- `todo!` / `unimplemented!` / `unreachable!` → 2.3
- `tracing` / `#[instrument]` → 4.3
- `with_capacity` → 11.2

## 扩展阅读

- 官方：[Appendix D](https://doc.rust-lang.org/book/appendix-04-useful-development-tools.html)、[Cargo Profiles](https://doc.rust-lang.org/cargo/reference/profiles.html)、[`std::backtrace`](https://doc.rust-lang.org/std/backtrace/index.html)、[Clippy lint 列表](https://rust-lang.github.io/rust-clippy/master/index.html)、[rustfmt 配置项](https://rust-lang.github.io/rustfmt/)
- 性能：[The Rust Performance Book](https://nnethercote.github.io/perf-book/)（强烈推荐）、[min-sized-rust](https://github.com/johnthagen/min-sized-rust)、[Rust 编译加速](https://corrode.dev/blog/tips-for-faster-rust-compile-times/)
- 工具：[samply](https://github.com/mstange/samply)、[cargo-flamegraph](https://github.com/flamegraph-rs/flamegraph)、[cargo-bloat](https://github.com/RazrFalcon/cargo-bloat)、[cargo-expand](https://github.com/dtolnay/cargo-expand)、[Miri](https://github.com/rust-lang/miri)、[criterion](https://github.com/bheisler/criterion.rs)、[divan](https://github.com/nvzqz/divan)、[tracing](https://docs.rs/tracing)
- 调试器：[CodeLLDB](https://github.com/vadimcn/codelldb)、[LLDB 命令对照表（对照 GDB）](https://lldb.llvm.org/use/map.html)
- 相关章节：[ch09-error-handling.md](ch09-error-handling.md)、[ch11-testing.md](ch11-testing.md)、[ch16-concurrency.md](ch16-concurrency.md)、[x04-toolchain-and-workflow.md](x04-toolchain-and-workflow.md)
