# 第 12 章 I/O 项目：写一个命令行程序（An I/O Project: Building a Command Line Program）

> 对应官方：[ch12-00 An I/O Project](https://doc.rust-lang.org/book/ch12-00-an-io-project.html) · [12.1 Accepting Command Line Arguments](https://doc.rust-lang.org/book/ch12-01-accepting-command-line-arguments.html) · [12.2 Reading a File](https://doc.rust-lang.org/book/ch12-02-reading-a-file.html) · [12.3 Refactoring to Improve Modularity and Error Handling](https://doc.rust-lang.org/book/ch12-03-improving-error-handling-and-modularity.html) · [12.4 Developing the Library's Functionality with TDD](https://doc.rust-lang.org/book/ch12-04-testing-the-librarys-functionality.html) · [12.5 Working with Environment Variables](https://doc.rust-lang.org/book/ch12-05-working-with-environment-variables.html) · [12.6 Redirecting Errors to Standard Error](https://doc.rust-lang.org/book/ch12-06-writing-to-stderr-instead-of-stdout.html)
>
> 配套演示：
> - `cargo run -p lab --bin p03_minigrep -- to lab/src/bin/p03_minigrep/poem.txt`（成品，带单元测试：`cargo test -p lab --bin p03_minigrep`）
> - `cargo run -p lab-ext --bin e12_minigrep_clap -- -i -n to lab/src/bin/p03_minigrep/poem.txt`（同一个程序，用 clap 重写）
> - `cargo test -p lab --bin c11_test_basics`（本章 TDD 要用到的测试写法，见 [第 11 章](ch11-testing.md)）
>
> 难度：入门 → 进阶 · 阅读时间：约 50 分钟

这一章把第 1–11 章学到的东西**串成一个真实的小程序**：一个迷你版 `grep`（命令行文本搜索工具）。它不教新语法，教的是**怎么组织一个 Rust 程序**：参数怎么解析、错误怎么往上抛、逻辑和入口怎么拆开、怎么先写测试再写实现。

## 本章你会学到

- 读命令行参数（`std::env::args`）和环境变量（`std::env::var`）
- 读文件（`std::fs::read_to_string`）
- “`main` 瘦、`lib` 胖”的二进制项目组织原则
- 把 `panic!` 换成 `Result`，用 `Box<dyn Error>` 和 `?` 往上抛错误
- `unwrap_or_else` + 闭包 + `process::exit` 的错误收口方式
- 测试驱动开发（TDD）：红 → 绿 → 重构
- 用 `eprintln!` 把错误写到标准错误（stderr），让重定向不混入正常输出
- 官方没讲的：`args_os`、`ExitCode`、流式读大文件、读 stdin、用 `clap` 重写

## 12.0 我们要做什么

`minigrep` 接收两个参数：**要找的字符串**和**文件路径**，打印文件中含有该字符串的行：

```bash
cargo run -- searchstring example-filename.txt
```

我们用 Emily Dickinson 的诗做测试文本（`lab/src/bin/p03_minigrep/poem.txt`，9 行，含一个空行）：

```text
I'm nobody! Who are you?
Are you nobody, too?
Then there's a pair of us - don't tell!
They'd banish us, you know.

How dreary to be somebody!
How public, like a frog
To tell your name the livelong day
To an admiring bog!
```

> 🧠 对比：iOS 开发里相当于写一个 `swift run` 的小命令行工具（`swift-argument-parser` 解析参数）。Rust 在这方面特别擅长：ripgrep（`rg`）、fd、bat、exa/eza 都是 Rust 写的，也都是从这种“读参数、读文件、输出结果”的骨架长大的。

> 💡 小知识：本章所有“阶段版”源码，我都放在 `/tmp` 沙箱里**逐个编译、运行过**，下面贴的输出是真实输出。最终成品是 `lab/src/bin/p03_minigrep/`（目录里是 `main.rs` + `config.rs` + `search.rs`，用子模块复刻了书里 `main.rs + lib.rs` 的分层）。

运行方式的小提醒：`cargo run` 之后的 `--` 把参数分成两段。`--` 之前给 cargo（比如 `--release`、`-p lab --bin p03_minigrep`），之后原样交给你的程序：

```bash
cargo run -p lab --bin p03_minigrep -- to lab/src/bin/p03_minigrep/poem.txt
#         └──── cargo 的参数 ────┘    └──── 你的程序的参数 ────┘
```

## 12.1 接收命令行参数（Accepting Command Line Arguments）

### 12.1.1 读取参数值（Reading the Argument Values）

标准库的 `std::env::args()` 返回一个**迭代器**（iterator），依次产出命令行里的每个参数。迭代器本章先当“能被 `collect` 成 `Vec` 的东西”来用，第 13 章详细讲。

```rust,no_run
use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();
    dbg!(args);
}
```

两点说明：

- `env::args()` 要**写全路径** `env::args`（不是 `use std::env::args`）。惯例是引入父模块 `env`，调用时带上模块名，这样一眼看出 `args` 来自哪里，而且避免和你自己定义的 `args` 变量重名。
- `collect()` 必须告诉它收集成什么：`Vec<String>`（类型标注 `let args: Vec<String>`）。不写会报错 E0283（`type annotations needed`，见“常见编译错误”）。
- `dbg!` 把表达式的值用 `{:#?}` 格式打印到 **stderr**，附带文件名和行号。注意 `dbg!(args)` 会**拿走** `args` 的所有权（宏接收的是值），要保留就写 `dbg!(&args)`。

运行（`s01` 是我编译出来的可执行文件）：

```bash
./s01 needle haystack
```

```text
[s01.rs:5:5] args = [
    "./s01",
    "needle",
    "haystack",
]
```

用 `cargo run -- needle haystack` 时第 0 项会是 `target/debug/minigrep`（你的二进制路径）。

**第 0 个元素是程序自己的名字/路径**，这是从 C 语言 `argv[0]` 传下来的约定，所以真正的参数从下标 1 开始。

> 🧠 对比：C/C++ 的 `argv[0]`、Python 的 `sys.argv[0]`、Java 的 `args`（**不含**程序名）。Swift 的 `CommandLine.arguments` 和 Rust 一样，第 0 项是程序路径。

### 12.1.2 `args` 函数与非法 Unicode（The `args` Function and Invalid Unicode）

`env::args()` 要求每个参数都是**合法 Unicode**，否则会 **panic**。我用一个含非法字节 `\xFF` 的参数验证过：

```text
thread 'main' panicked at .../library/std/src/env.rs:876:51:
called `Result::unwrap()` on an `Err` value: "\xFF"
```

需要处理任意字节序列的参数（比如文件名，Unix 文件名可以不是合法 UTF-8），用 `env::args_os()`，它产出 `OsString`：

```rust
use std::env;
use std::ffi::OsString;

fn main() {
    // args() 遇到非法 Unicode 会 panic；args_os() 返回 OsString，不会
    let args: Vec<OsString> = env::args_os().collect();
    println!("{:?}", args.len());

    // var 与 var_os：值不是合法 Unicode 时，var 返回 Err(NotUnicode)
    match env::var("IGNORE_CASE") {
        Ok(v) => println!("IGNORE_CASE = {v}"),
        Err(env::VarError::NotPresent) => println!("未设置"),
        Err(env::VarError::NotUnicode(_)) => println!("不是合法 Unicode"),
    }
    println!("is_some = {}", env::var_os("IGNORE_CASE").is_some());
}
```

输出（不带参数、环境变量未设置时）：

```text
1
未设置
is_some = false
```

> 💡 小知识：`env::var(key)` 返回 `Result<String, VarError>`；`env::var_os(key)` 返回 `Option<OsString>`。判断“有没有设置”用 `var_os(..).is_some()` 更严谨，因为 `var(..).is_ok()` 在值不是合法 Unicode 时会得到 `Err(NotUnicode)`，被误判为“没设置”。本章的成品为了和书里一致用了 `is_ok()`。
>
> 🔍 想不起名字时：`OsString` / `OsStr` 是“操作系统给的字符串”，`Path` / `PathBuf` 底层也是它们。见 [x02-std-tour.md](x02-std-tour.md)。

### 12.1.3 把参数值存进变量（Saving the Argument Values in Variables）

程序需要使用这两个值，把它们绑定到有意义的变量名上：

```rust,no_run
use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();

    let query = &args[1];
    let file_path = &args[2];

    println!("Searching for {query}");
    println!("In file {file_path}");
}
```

这版有几个“不好”，书里后面会逐一修掉：

- 如果用户没传够参数，`args[1]` 会 **panic: index out of bounds**——对用户很不友好。
- `query` 和 `file_path` 是引用 `&String`，只要 `args` 活着就有效。

## 12.2 读取文件（Reading a File）

`std::fs::read_to_string(path)` 一次把整个文件读成 `String`，返回 `io::Result<String>`。这里先粗暴地 `.expect(..)`：

```rust,no_run
use std::env;
use std::fs;

fn main() {
    let args: Vec<String> = env::args().collect();

    let query = &args[1];
    let file_path = &args[2];

    println!("Searching for {query}");
    println!("In file {file_path}");

    let contents = fs::read_to_string(file_path)
        .expect("Should have been able to read the file");

    println!("With text:\n{contents}");
}
```

（和上一节是同一份代码：12.1.3 和 12.2 在书里是连续演进的，这份就是 12.2 结束时的 `main.rs`。）

运行 `./s02 test poem.txt`（取前 5 行）：

```text
Searching for test
In file poem.txt
With text:
I'm nobody! Who are you?
Are you nobody, too?
```

文件不存在时：

```text
Searching for a
In file nofile.txt

thread 'main' panicked at s02.rs:14:10:
Should have been able to read the file: Os { code: 2, kind: NotFound, message: "No such file or directory" }
```

程序能跑，但 `main` 现在一个函数干了好几件事，错误处理也粗糙。接下来是整章的主线——**重构**。

> 💡 小知识：`read_to_string` 要求内容是合法 UTF-8，遇到二进制文件会得到 `Err(InvalidData)`。只想要字节用 `fs::read(path)` 得到 `Vec<u8>`。**大文件**不该整个读进内存，见 12.7 的流式读取。
>
> 🛠️ 社区实践：路径参数的类型：书里用 `String`；真实项目更常用 `PathBuf`（clap 能直接解析成 `PathBuf`）。`fs::read_to_string` 接受任何 `AsRef<Path>`，`&str`、`String`、`&Path`、`PathBuf` 都行。

## 12.3 重构以改善模块化和错误处理（Refactoring to Improve Modularity and Error Handling）

官方列出的四个问题：

1. `main` 同时做“解析参数”和“读文件”，职责过多；
2. 配置变量（`query`、`file_path`）和程序逻辑变量（`contents`）混在一起，随着程序变大会越来越乱；
3. `.expect` 的错误信息永远是同一句，不管是文件不存在还是没权限；
4. 没传够参数时 panic 信息是“index out of bounds”，用户看不懂。

### 12.3.1 二进制项目的关注点分离（Separation of Concerns for Binary Projects）

Rust 社区对“`main` 越来越长的二进制项目”有一套成熟的拆分指南：

1. 把程序拆成 `main.rs` 和 `lib.rs`，**业务逻辑放进 `lib.rs`**；
2. 命令行解析逻辑如果简单，可以留在 `main.rs`；
3. 解析逻辑变复杂时，也移到 `lib.rs`；
4. 留在 `main` 里的职责应当只有：**调用解析 → 设置配置 → 调用 `lib` 的 `run` → 处理 `run` 返回的错误**。

> 为什么？因为 `main` 里的代码**没法被测试**（你不能“调用 main 然后比较返回值”，也没法给它做集成测试，见 [11.3.3](ch11-testing.md)），而 `lib.rs` 里的函数可以。`main` 瘦到“显然没有 bug”为止。

### 12.3.2 提取参数解析器（Extracting the Argument Parser）

先把解析逻辑搬到单独函数 `parse_config`，返回一个元组 `(query, file_path)`：

```rust,no_run
use std::env;
use std::fs;

fn main() {
    let args: Vec<String> = env::args().collect();

    let (query, file_path) = parse_config(&args);

    println!("Searching for {query}");
    println!("In file {file_path}");

    let contents = fs::read_to_string(file_path)
        .expect("Should have been able to read the file");

    println!("With text:\n{contents}");
}

fn parse_config(args: &[String]) -> (&str, &str) {
    let query = &args[1];
    let file_path = &args[2];

    (query, file_path)
}
```

### 12.3.3 组合配置值（Grouping Configuration Values）

返回元组是个“坏味道”：`(&str, &str)` 看不出哪个是 query、哪个是 file_path，而且两个值本来就是**一个配置的两部分**。换成结构体：

```rust,no_run
use std::env;
use std::fs;

struct Config {
    query: String,
    file_path: String,
}

fn main() {
    let args: Vec<String> = env::args().collect();

    let config = parse_config(&args);

    println!("Searching for {}", config.query);
    println!("In file {}", config.file_path);

    let contents = fs::read_to_string(config.file_path)
        .expect("Should have been able to read the file");

    println!("With text:\n{contents}");
}

fn parse_config(args: &[String]) -> Config {
    let query = args[1].clone();
    let file_path = args[2].clone();

    Config { query, file_path }
}
```

注意这里用了 `.clone()`：`Config` 拥有自己的 `String`，不再借用 `args`。

> ⚠️ 坑：`clone` 会多一次内存复制。书里的话：“用 `clone` 有点低效，但换来代码简单，初学者先别纠结。”第 13 章用迭代器把这次 `clone` 去掉（`Config::build` 直接**接管** `String` 的所有权，见 [第 13 章](ch13-closures-iterators.md)）。
>
> 🛠️ 社区实践：对“只在启动时跑一次”的几十字节字符串，`clone` 的成本可以忽略；别因为它而把代码搞复杂。真正要警惕的是**循环里**的 clone。

### 12.3.4 为 Config 创建构造函数（Creating a Constructor for Config）

`parse_config` 的本质就是“创建 `Config`”，所以改成关联函数 `Config::new`（习惯上构造函数叫 `new`）：

```rust,no_run
use std::env;
use std::fs;

struct Config {
    query: String,
    file_path: String,
}

impl Config {
    fn new(args: &[String]) -> Config {
        if args.len() < 3 {
            panic!("not enough arguments");
        }

        let query = args[1].clone();
        let file_path = args[2].clone();

        Config { query, file_path }
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();

    let config = Config::new(&args);

    println!("Searching for {}", config.query);
    println!("In file {}", config.file_path);

    let contents = fs::read_to_string(config.file_path)
        .expect("Should have been able to read the file");

    println!("With text:\n{contents}");
}
```

运行 `./s05`（没给参数）：

```text
thread 'main' panicked at s05.rs:12:13:
not enough arguments
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

### 12.3.5 修复错误处理（Fixing the Error Handling）

#### 改进错误信息（Improving the Error Message）

没传参数时，`Config::new` 里加了长度检查：`args.len() < 3` 就 `panic!("not enough arguments")`。比 `index out of bounds` 好懂一点，但还有两个问题：

- 用户看到的是一大串 panic 信息（线程名、文件行号、backtrace 提示），**这些是给程序员看的**，不是给终端用户的。
- **`panic!` 适合“程序有 bug”，不适合“用户输入有问题”**。参数不够属于后者。

#### 返回 Result 而不是调用 panic!（Returning a Result Instead of Calling panic!）

让构造函数返回 `Result<Config, &'static str>`：成功是 `Ok(Config)`，失败是 `Err(错误信息)`，把“怎么处理”的决定权交给调用方。名字也从 `new` 改成 `build`：

> 💡 小知识：习惯上 `new` 暗示“不会失败”（第 9 章：会失败的构造函数用 `build` / `try_new` / `from_xxx`）。标准库里 `Vec::new` 永远成功，而解析类的叫 `str::parse`、`TryFrom::try_from`。
>
> `&'static str` 是字符串字面量的类型，因为错误信息就是写死的字面量，生命周期是整个程序运行期。想携带动态信息（比如哪个参数缺失）就要换成 `String` 或自定义错误类型，见 [第 9 章](ch09-error-handling.md)。

#### 调用 Config::build 并处理错误（Calling Config::build and Handling Errors）

`main` 里要处理 `Result`：错误时打印用户友好的信息并以**非 0 退出码**退出。用 `unwrap_or_else`，它接受一个闭包（第 13 章详讲）：`Ok(v)` 时返回 `v`，`Err(e)` 时调用闭包，把 `e` 传进去：

```rust,no_run
use std::env;
use std::fs;
use std::process;

struct Config {
    query: String,
    file_path: String,
}

impl Config {
    fn build(args: &[String]) -> Result<Config, &'static str> {
        if args.len() < 3 {
            return Err("not enough arguments");
        }

        let query = args[1].clone();
        let file_path = args[2].clone();

        Ok(Config { query, file_path })
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();

    let config = Config::build(&args).unwrap_or_else(|err| {
        println!("Problem parsing arguments: {err}");
        process::exit(1);
    });

    println!("Searching for {}", config.query);
    println!("In file {}", config.file_path);

    let contents = fs::read_to_string(config.file_path)
        .expect("Should have been able to read the file");

    println!("With text:\n{contents}");
}
```

- `unwrap_or_else(|err| { ... })`：`|err|` 是闭包的参数列表。闭包里 `process::exit(1)` 立即结束整个进程，退出码 1（惯例：非 0 表示失败）。
- `process::exit` 的返回类型是 `!`（never 类型），所以它可以出现在“本该返回 `Config`”的位置——编译器知道这条路径永远不会返回。

运行不带参数：

```text
$ ./s06; echo "exit=$?"
Problem parsing arguments: not enough arguments
exit=1
```

没有 panic 的噪音，只有一句人话，外加正确的退出码。

> ⚠️ 坑：`process::exit` **不会运行当前栈上变量的 `Drop`**（它直接终止进程）。所以只在 `main` 的最外层、没有需要清理的资源时才用；否则让错误一路 `return` 回 `main`，再决定退出码（见 12.7 的 `ExitCode`）。

### 12.3.6 从 main 提取逻辑（Extracting Logic from main）

`main` 里“读文件并打印”的逻辑搬到 `run(config)`，`main` 只剩“组装 → 调用 → 处理错误”：

#### `run` 返回错误（Returning Errors from the `run` Function）

`run` 里的 `fs::read_to_string(..)` 可能失败，不再 `expect`（会 panic），而是用 `?` 把错误**往上抛**，所以返回类型是 `Result<(), Box<dyn Error>>`：

- `()`：成功时没有有意义的值；
- `Box<dyn Error>`：“任何实现了 `Error` trait 的错误类型”的**装箱版**。`io::Error`、`ParseIntError`……都可以被 `?` 自动转换成它。第 9 章和第 17 章会反复遇到它。
- `?`：遇到 `Err(e)` 时 `return Err(e.into())`，遇到 `Ok(v)` 时取出 `v`。

#### 在 main 中处理 `run` 返回的错误（Handling Errors Returned from `run` in `main`）

`run` 成功时返回 `()`，我们不需要那个值，所以不用 `unwrap_or_else`，而用 `if let Err(e) = run(config)`：

```rust,no_run
use std::env;
use std::error::Error;
use std::fs;
use std::process;

struct Config {
    query: String,
    file_path: String,
}

impl Config {
    fn build(args: &[String]) -> Result<Config, &'static str> {
        if args.len() < 3 {
            return Err("not enough arguments");
        }

        let query = args[1].clone();
        let file_path = args[2].clone();

        Ok(Config { query, file_path })
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();

    let config = Config::build(&args).unwrap_or_else(|err| {
        println!("Problem parsing arguments: {err}");
        process::exit(1);
    });

    println!("Searching for {}", config.query);
    println!("In file {}", config.file_path);

    if let Err(e) = run(config) {
        println!("Application error: {e}");
        process::exit(1);
    }
}

fn run(config: Config) -> Result<(), Box<dyn Error>> {
    let contents = fs::read_to_string(config.file_path)?;

    println!("With text:\n{contents}");

    Ok(())
}
```

运行（文件不存在）：

```text
$ ./s07 a nofile.txt; echo "exit=$?"
Searching for a
In file nofile.txt
Application error: No such file or directory (os error 2)
exit=1
```

> 🧠 对比：Swift 的 `throws` + `try` 对应 `Result` + `?`；`Box<dyn Error>` 近似 Swift 里的 `any Error`。Rust 的差别在于**错误必须显式出现在返回类型里**，调用者不能假装没看见。
>
> 💡 小知识：`main` 本身也可以返回 `Result<(), Box<dyn Error>>`：出错时 Rust 会打印 `Error: {err:?}`（注意是 **Debug** 格式）并以退出码 1 结束。省事，但控制不了错误消息格式，所以正式程序更常用上面这种“自己 `if let Err`”或下面的 `ExitCode`。

### 12.3.7 把代码拆进库 crate（Splitting Code into a Library Crate）

最后一步：把除 `main` 之外的所有东西搬进 `src/lib.rs`，并把需要被外部调用的项标成 `pub`。`main.rs` 通过 crate 名 `minigrep` 引用它们：

先是 `src/lib.rs`（`Config`、`build`、`run` 全部变成 `pub`）：

```rust
use std::error::Error;
use std::fs;

pub struct Config {
    pub query: String,
    pub file_path: String,
}

impl Config {
    pub fn build(args: &[String]) -> Result<Config, &'static str> {
        if args.len() < 3 {
            return Err("not enough arguments");
        }

        let query = args[1].clone();
        let file_path = args[2].clone();

        Ok(Config { query, file_path })
    }
}

pub fn run(config: Config) -> Result<(), Box<dyn Error>> {
    let contents = fs::read_to_string(config.file_path)?;

    println!("With text:\n{contents}");

    Ok(())
}
```

再是瘦身后的 `src/main.rs`：

```rust,ignore
use std::env;
use std::process;

use minigrep::Config;

fn main() {
    let args: Vec<String> = env::args().collect();

    let config = Config::build(&args).unwrap_or_else(|err| {
        println!("Problem parsing arguments: {err}");
        process::exit(1);
    });

    println!("Searching for {}", config.query);
    println!("In file {}", config.file_path);

    if let Err(e) = minigrep::run(config) {
        println!("Application error: {e}");
        process::exit(1);
    }
}
```

> 💡 小知识：同一个 package 里同时有 `src/lib.rs` 和 `src/main.rs` 时，cargo 会生成**两个 crate**：库 crate（crate 名 = package 名，这里是 `minigrep`）和二进制 crate。`main.rs` 对库来说就是一个普通的外部使用者，所以用 `use minigrep::Config;` 并且库里的项必须 `pub`。
>
> 🧠 对比：iOS 里类似“把逻辑抽到一个 framework / Swift Package 里，App Target 只留 `@main` 入口”。
>
> 🛠️ 社区实践：ripgrep 就是这个结构的放大版：`crates/core`（入口）+ `crates/searcher`、`crates/regex` 等一堆库 crate。项目大到一定程度后，从“单 crate 里 lib+main”进化成“workspace 里多个库 crate + 一个薄薄的二进制”，见 [第 14 章](ch14-cargo-and-crates-io.md)。

本仓库的 `lab` 是“每个文件一个独立 bin”的结构，没法给某个 bin 单独挂 `lib.rs`，所以 `p03_minigrep` 用 **子模块** 复刻同样的分层：

```text
p03_minigrep/
├── main.rs     入口：解析参数 -> 调用 run -> 错误打印到 stderr 并以非 0 退出
├── config.rs   Config 与 Config::build
├── search.rs   纯函数 search / search_case_insensitive（带单元测试）
└── poem.txt    示例文本
```

与书里的区别：`main.rs` 用 `mod config; mod search;` 而不是 `use minigrep::...`。分层思想相同：**纯逻辑 / 配置 / 入口**三分，纯逻辑可以单独测。


## 12.4 用测试驱动开发完善库的功能（Developing the Library's Functionality with Test-Driven Development）

现在 `lib.rs` 里有了业务逻辑，可以专心写“搜索”这个功能了，而且它是**纯函数**（输入字符串，输出结果），非常适合 TDD（Test-Driven Development，测试驱动开发）：

1. 先写一个**会失败**的测试，确认它因为你预期的原因失败；
2. 写最少的代码让它通过；
3. 重构，同时保持测试通过；
4. 回到第 1 步。

> 🧠 对比：这就是 TDD 的“红 → 绿 → 重构”（red-green-refactor）。Rust 里的特别之处：第 1 步“让测试编译通过”本身就有价值，编译器会逼你先把函数签名（含**生命周期**）想清楚。

### 12.4.1 编写一个失败的测试（Writing a Failing Test）

我们要的函数 `search(query, contents)` 返回 `contents` 里含 `query` 的所有行。先写个**空壳** + 测试：

```rust
pub fn search<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    vec![]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_result() {
        let query = "duct";
        let contents = "\
Rust:
safe, fast, productive.
Pick three.";

        assert_eq!(vec!["safe, fast, productive."], search(query, contents));
    }
}
```

运行（我用 `rustc --test` 编译运行了这段，除了测试结果还有两个“未使用变量”的警告，因为空壳没用到参数）：

```text
running 1 test
test tests::one_result ... FAILED

failures:

---- tests::one_result stdout ----

thread 'tests::one_result' panicked at l1.rs:17:9:
assertion `left == right` failed
  left: ["safe, fast, productive."]
 right: []
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    tests::one_result

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

红了，而且原因正是我们想要的：期望 `["safe, fast, productive."]`，得到 `[]`。

**为什么签名里要写 `<'a>`？** 先试试不写：

```rust,compile_fail,E0106
pub fn search(query: &str, contents: &str) -> Vec<&str> {
    vec![]
}

fn main() {}
```

```text
error[E0106]: missing lifetime specifier
 --> l2.rs:1:51
  |
1 | pub fn search(query: &str, contents: &str) -> Vec<&str> {
  |                      ----            ----         ^ expected named lifetime parameter
  |
  = help: this function's return type contains a borrowed value, but the signature does not say whether it is borrowed from `query` or `contents`
help: consider introducing a named lifetime parameter
  |
1 | pub fn search<'a>(query: &'a str, contents: &'a str) -> Vec<&'a str> {
  |              ++++         ++                 ++              ++
```

编译器不知道返回的切片借用自 `query` 还是 `contents`。我们**知道**返回的行来自 `contents`，所以只给 `contents` 和返回值标同一个生命周期 `'a`：`fn search<'a>(query: &str, contents: &'a str) -> Vec<&'a str>`。含义：只要 `contents` 活着，返回的 `Vec` 里的 `&str` 就有效。（编译器自己建议的那个“全标 `'a`”也能编译，但过度约束了 `query`。第 10 章生命周期有详解：[ch10-lifetimes.md](ch10-lifetimes.md)。）

### 12.4.2 编写能通过测试的代码（Writing Code to Pass the Test）

现在函数只返回空 `Vec`。实现思路：

1. 遍历 `contents` 的每一行：`str::lines()`（它能处理 `\n` 和 `\r\n`）；
2. 看这一行是否包含 `query`：`str::contains`；
3. 是就推进结果 `Vec`，不是就跳过；
4. 返回结果。

```rust
pub fn search<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    let mut results = Vec::new();

    for line in contents.lines() {
        if line.contains(query) {
            results.push(line);
        }
    }

    results
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_result() {
        let query = "duct";
        let contents = "\
Rust:
safe, fast, productive.
Pick three.";

        assert_eq!(vec!["safe, fast, productive."], search(query, contents));
    }
}
```

```text
test tests::one_result ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

> 💡 小知识：测试里字符串开头的反斜杠 `"\` 是**行续接**：告诉编译器“别把开头的换行符放进字符串”，这样 `contents` 第一行就是 `Rust:` 而不是空行。后面每行前面的缩进如果要保留，就不要缩进它们（书里的写法正是顶格）。

### 12.4.3 在 `run` 函数里使用 `search`（Using the `search` Function in the `run` Function）

把 `run` 里打印整个文件的那行，换成调用 `search` 并逐行打印：

```rust,ignore
pub fn run(config: Config) -> Result<(), Box<dyn Error>> {
    let contents = fs::read_to_string(config.file_path)?;

    for line in search(&config.query, &contents) {
        println!("{line}");
    }

    Ok(())
}
```

运行（`lib` 里是最终版 `m4`，输出相同）：

```text
$ ./m4 to poem.txt
Are you nobody, too?
How dreary to be somebody!
```

只有含小写 `to` 的两行：`nobody, too`、`somebody`。大写的 `To tell...` 不匹配——因为**大小写敏感**，这正是下一节要处理的。

> ⚠️ 坑：注意 `"Are you nobody, too?"` 能匹配 `to`——是因为 `too` 含 `to`，不是单词匹配。`contains` 是**子串**匹配，不是“整词”匹配。要整词匹配得用正则（`regex` crate 的 `\bto\b`）。

## 12.5 使用环境变量（Working with Environment Variables）

给 `minigrep` 增加**忽略大小写**的选项。用户可以通过环境变量打开它（也可以用命令行标志，成品 `p03_minigrep` 两种都支持，见 12.7）。书里选环境变量，是为了让你练习 `env::var`；而且“设一次，对本终端会话的所有后续调用生效”比每次敲标志方便。

### 12.5.1 为不区分大小写的 `search` 函数编写失败测试（Writing a Failing Test for the Case-Insensitive `search` Function）

TDD 第 1 步：新增 `search_case_insensitive` 的测试。同时改一下已有测试，让大小写敏感的那个明确包含一个大写干扰项 `Duct tape.`：

```rust,ignore
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_sensitive() {
        let query = "duct";
        let contents = "\
Rust:
safe, fast, productive.
Pick three.
Duct tape.";

        assert_eq!(vec!["safe, fast, productive."], search(query, contents));
    }

    #[test]
    fn case_insensitive() {
        let query = "rUsT";
        let contents = "\
Rust:
safe, fast, productive.
Pick three.
Trust me.";

        assert_eq!(
            vec!["Rust:", "Trust me."],
            search_case_insensitive(query, contents)
        );
    }
}
```

此时 `search_case_insensitive` 还不存在，编译报 E0425（找不到函数），这也是 TDD 里“红”的一种。

### 12.5.2 实现 `search_case_insensitive` 函数（Implementing the `search_case_insensitive` Function）

和 `search` 几乎一样，区别：**查询串和每一行都先转成小写再比较**，但返回的是**原始行**（不是小写版本）。

```rust
pub fn search_case_insensitive<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    let query = query.to_lowercase(); // 注意：变成了 String（新分配），遮蔽了同名参数
    let mut results = Vec::new();

    for line in contents.lines() {
        if line.to_lowercase().contains(&query) {
            results.push(line);
        }
    }

    results
}

fn main() {
    let text = "Rust:\nsafe, fast, productive.\nPick three.\nTrust me.";
    println!("{:?}", search_case_insensitive("rUsT", text));
}
```

```text
["Rust:", "Trust me."]
```

两个细节：

- `to_lowercase()` 返回 `String`（新分配的），所以 `contains(&query)` 要传 `&String`（自动解引用成 `&str`）。
- `to_lowercase` 对 Unicode **基本**正确（`'İ'`、德语 `ß` 这类有特殊规则的字符有边界情况），但对“忽略大小写”这个功能足够。严格场景要用 Unicode 大小写折叠（case folding）库。

> 🛠️ 社区实践：真实的 `grep` 会用 `regex` crate 的 `(?i)` 标志（`RegexBuilder::case_insensitive(true)`），避免对**每一行**都 `to_lowercase()` 分配一次字符串。小程序不用管，但这是 ripgrep 比朴素实现快的原因之一。

### 12.5.3 在 `Config` 里读取环境变量（Reading the Environment Variable in `Config`）

在 `Config` 里加一个 `ignore_case: bool`；`build` 里用 `env::var("IGNORE_CASE")` 检查——只关心“**有没有设置**”，不关心值是 `1` 还是 `true`，所以用 `.is_ok()`：

`run` 根据 `config.ignore_case` 选择调用哪个搜索函数。到这里，`lib.rs` 的最终形态（含测试）如下：

```rust
use std::env;
use std::error::Error;
use std::fs;

pub struct Config {
    pub query: String,
    pub file_path: String,
    pub ignore_case: bool,
}

impl Config {
    pub fn build(args: &[String]) -> Result<Config, &'static str> {
        if args.len() < 3 {
            return Err("not enough arguments");
        }

        let query = args[1].clone();
        let file_path = args[2].clone();

        let ignore_case = env::var("IGNORE_CASE").is_ok();

        Ok(Config {
            query,
            file_path,
            ignore_case,
        })
    }
}

pub fn run(config: Config) -> Result<(), Box<dyn Error>> {
    let contents = fs::read_to_string(config.file_path)?;

    let results = if config.ignore_case {
        search_case_insensitive(&config.query, &contents)
    } else {
        search(&config.query, &contents)
    };

    for line in results {
        println!("{line}");
    }

    Ok(())
}

pub fn search<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    let mut results = Vec::new();

    for line in contents.lines() {
        if line.contains(query) {
            results.push(line);
        }
    }

    results
}

pub fn search_case_insensitive<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    let query = query.to_lowercase();
    let mut results = Vec::new();

    for line in contents.lines() {
        if line.to_lowercase().contains(&query) {
            results.push(line);
        }
    }

    results
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_sensitive() {
        let query = "duct";
        let contents = "\
Rust:
safe, fast, productive.
Pick three.
Duct tape.";

        assert_eq!(vec!["safe, fast, productive."], search(query, contents));
    }

    #[test]
    fn case_insensitive() {
        let query = "rUsT";
        let contents = "\
Rust:
safe, fast, productive.
Pick three.
Trust me.";

        assert_eq!(
            vec!["Rust:", "Trust me."],
            search_case_insensitive(query, contents)
        );
    }
}
```

测试结果（`rustc --test` 编译运行）：

```text
test tests::case_insensitive ... ok
test tests::case_sensitive ... ok
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

运行：

```text
$ IGNORE_CASE=1 ./m4 to poem.txt
Are you nobody, too?
How dreary to be somebody!
To tell your name the livelong day
To an admiring bog!
```

多出来的两行以大写 `To` 开头。不带环境变量的 `./m4 to poem.txt` 只有前两行。

不同 shell 设置环境变量的写法：

| Shell | 只对这一条命令生效 | 对当前会话生效 |
|---|---|---|
| bash / zsh（macOS、Linux） | `IGNORE_CASE=1 cargo run -- to poem.txt` | `export IGNORE_CASE=1`；取消 `unset IGNORE_CASE` |
| fish | `env IGNORE_CASE=1 cargo run -- to poem.txt` | `set -x IGNORE_CASE 1` |
| PowerShell | `$Env:IGNORE_CASE=1; cargo run -- to poem.txt` | 同左；取消 `Remove-Item Env:IGNORE_CASE` |

> ⚠️ 坑：因为用的是 `is_ok()`，`IGNORE_CASE=0` **也会**开启忽略大小写（只要设置了就算）。想要“值为 0/false 才关闭”，要自己解析值：`env::var("IGNORE_CASE").is_ok_and(|v| v != "0")`。
>
> 💡 小知识：命令行参数和环境变量**同时**提供时谁优先？书里没规定；约定是 **命令行参数 > 环境变量 > 配置文件 > 默认值**（越靠近用户这次的意图，优先级越高）。成品 `p03_minigrep` 里的 `-i` 与 `IGNORE_CASE` 是“任一开启即开启”，简单但不满足这个约定；`clap` 的 `#[arg(env = "IGNORE_CASE")]`（需要开启 clap 的 `env` feature）会替你按约定处理。
>
> 🛠️ 社区实践：命令行工具的配置通常三层：**标志 → 环境变量（前缀如 `MYAPP_`）→ 配置文件**。`clap` 管前两层，`config` / `figment` crate 管合并配置文件。

## 12.6 把错误信息写到标准错误而不是标准输出（Redirecting Errors to Standard Error）

终端程序有**两条**输出流：

| 流 | 文件描述符 | Rust | 用途 |
|---|---|---|---|
| stdout（标准输出） | 1 | `println!` / `print!` | **程序的结果**，应该能被管道/重定向安全地接走 |
| stderr（标准错误） | 2 | `eprintln!` / `eprint!` | 诊断信息、错误、进度 |

### 12.6.1 检查错误写到了哪里（Checking Where Errors Are Written）

到目前为止错误都用 `println!`，所以走的是 stdout。把输出重定向到文件试试（`m0` 是 12.3.7 的版本，不带参数，会触发参数错误）：

```text
$ ./m0 > output.txt; echo "exit=$?"
exit=1
$ cat output.txt
Problem parsing arguments: not enough arguments
```

终端上什么都没看到——错误信息被重定向进了 `output.txt`。用户完全不知道出错了。

### 12.6.2 把错误打印到标准错误（Printing Errors to Standard Error）

所有“错误”输出改成 `eprintln!`（`main.rs` 里有两处）：

```rust,ignore
use std::env;
use std::process;

use minigrep::Config;

fn main() {
    let args: Vec<String> = env::args().collect();

    let config = Config::build(&args).unwrap_or_else(|err| {
        eprintln!("Problem parsing arguments: {err}");
        process::exit(1);
    });

    if let Err(e) = minigrep::run(config) {
        eprintln!("Application error: {e}");
        process::exit(1);
    }
}
```

再来一次：

```text
$ ./m4 > output.txt; echo "exit=$?"
Problem parsing arguments: not enough arguments
exit=1
$ cat output.txt        # 空，什么都没有
```

错误显示在终端，`output.txt` 保持干净。成功时则正好相反——结果进文件：

```text
$ ./m4 to poem.txt > output.txt
$ cat output.txt
Are you nobody, too?
How dreary to be somebody!
```

反方向也可以验证：`2>/dev/null` 丢弃 stderr，结果照常；出错时 `./m4 2>/dev/null` 什么都不打印，只剩退出码 1。

> 🧠 对比：Swift 里 `print(...)` 走 stdout，写 stderr 要 `FileHandle.standardError.write(...)`；Rust 的 `eprintln!` 一句话。Python 的 `print(..., file=sys.stderr)`。Unix 管道 `a | b` 只接 stdout，stderr 照样显示在终端——这正是区分两条流的意义。
>
> 💡 小知识：Rust 的 stdout 是**行缓冲**的（遇到换行才真正写出），stderr 无缓冲。所以 `print!`（不带换行）之后想让提示立刻出现，要 `use std::io::Write; std::io::stdout().flush()?;`。另外，stdout 和 stderr 被重定向到不同地方时，两者之间的先后顺序没有保证。
>
> 💡 小知识：`println!` 在 stdout 被关闭（比如 `./m4 ... | head -1`，`head` 读完提前退出）时**可能 panic**（`println!` 写失败就 panic，典型信息是 `failed printing to stdout: Broken pipe`）[未验证具体触发条件]。严肃的命令行工具会用 `writeln!(out, ...)` 并处理 `BrokenPipe` 错误；本章不展开。
>
> 🛠️ 社区实践：日志也走 stderr。`tracing` / `env_logger` 默认写 stderr，原因同上。

## 12.7 成品对照与进阶（官方没写的部分）

### 12.7.1 成品：`p03_minigrep`（纯 std）

```bash
cargo run -p lab --bin p03_minigrep -- to lab/src/bin/p03_minigrep/poem.txt
cargo run -p lab --bin p03_minigrep -- -i to lab/src/bin/p03_minigrep/poem.txt
IGNORE_CASE=1 cargo run -p lab --bin p03_minigrep -- to lab/src/bin/p03_minigrep/poem.txt
cargo test -p lab --bin p03_minigrep
```

相对书里的版本：

- `Config::build` 接 `impl Iterator<Item = String>`（第 13 章的改进，去掉了 `clone`）；
- 额外支持 `-i` / `--ignore-case`（顺序随意），多余参数返回 `Err("Too many arguments")`；
- 错误走 `eprintln!` + 退出码 1；
- `config.rs` 和 `search.rs` 里各有单元测试，共 8 个（运行 `cargo test -p lab --bin p03_minigrep` 全部通过）。

### 12.7.2 用 clap 重写：`e12_minigrep_clap`

手写参数解析是为了学语言。真实项目几乎都用 [`clap`](https://crates.io/crates/clap)：

```bash
cargo run -p lab-ext --bin e12_minigrep_clap -- --help
```

```text
Usage: e12_minigrep_clap [OPTIONS] <QUERY> <FILE>

Arguments:
  <QUERY>  要搜索的字符串
  <FILE>   要读取的文件

Options:
  -i, --ignore-case  忽略大小写（也可以设置环境变量 IGNORE_CASE）
  -n, --line-number  输出行号
  -c, --count        只输出匹配的行数
  -h, --help         Print help
  -V, --version      Print version
```

整个参数结构就是这么一个 struct，**`///` 文档注释自动变成帮助文字**：

```rust,ignore
#[derive(Parser, Debug)]
#[command(version)]
struct Cli {
    /// 要搜索的字符串
    query: String,
    /// 要读取的文件
    file: PathBuf,
    /// 忽略大小写（也可以设置环境变量 IGNORE_CASE）
    #[arg(short, long)]
    ignore_case: bool,
    /// 输出行号
    #[arg(short = 'n', long)]
    line_number: bool,
    /// 只输出匹配的行数
    #[arg(short, long)]
    count: bool,
}
```

（完整的可运行代码在 `lab-ext/src/bin/e12_minigrep_clap.rs`，上面片段是其中一段，所以标成 `ignore`。）

实测几种情况：

```text
$ e12_minigrep_clap -i -n to poem.txt
2: Are you nobody, too?
6: How dreary to be somebody!
8: To tell your name the livelong day
9: To an admiring bog!

$ e12_minigrep_clap -c -i to poem.txt
4

$ e12_minigrep_clap to                # 缺参数：clap 自己处理，退出码 2
error: the following required arguments were not provided:
  <FILE>

Usage: e12_minigrep_clap <QUERY> <FILE>

For more information, try '--help'.

$ e12_minigrep_clap x nofile.txt      # 运行期错误：anyhow 的 context 链，退出码 1
Error: 无法读取文件 nofile.txt

Caused by:
    No such file or directory (os error 2)
```

对比手写版，clap + anyhow 给了你：自动 `--help`/`--version`、更好的错误信息、短/长选项、子命令能力、类型化解析（`PathBuf`、数字、枚举），以及 `Cli::command().debug_assert()` 这个自检测试。错误处理分层也更清楚：**参数错误由 clap 处理（退出码 2），运行期错误由 anyhow 汇总（退出码 1）**。

> 🛠️ 社区实践：几乎所有 Rust 命令行工具都是 `clap`（derive 风格）+ `anyhow`（应用层错误）+ `thiserror`（库层错误）这个组合。更轻量的备选有 `lexopt`、`pico-args`、`argh`。详见 [x03-community-crates.md](x03-community-crates.md)。

### 12.7.3 用 `ExitCode` 控制退出码（比 `process::exit` 更讲规矩）

`main` 可以返回 `std::process::ExitCode`。这样错误一路 `return` 回 `main`，栈上的变量**会**正常 `Drop`，不像 `process::exit` 那样直接杀进程：

```rust,no_run
use std::process::ExitCode;

fn run() -> Result<(), String> {
    Err("boom".to_string())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("Application error: {e}");
            ExitCode::from(2)
        }
    }
}
```

```text
$ ./x1; echo "exit=$?"
Application error: boom
exit=2
```

> 💡 小知识：Unix 惯例退出码：0 成功，1 一般错误，2 命令行用法错误（clap 用的就是 2），126/127 找不到/不可执行命令，128+N 被信号 N 终止。

### 12.7.4 流式读取大文件

`read_to_string` 把整个文件放进内存。搜索类工具应当**一行一行读**，内存占用只取决于最长的那一行：

```rust,no_run
use std::fs::File;
use std::io::{self, BufRead, BufReader};

fn grep_streaming(query: &str, path: &str) -> io::Result<Vec<String>> {
    let reader = BufReader::new(File::open(path)?);
    let mut hits = Vec::new();
    for line in reader.lines() {
        let line = line?; // 每次只读一行，大文件不会一次性进内存
        if line.contains(query) {
            hits.push(line);
        }
    }
    Ok(hits)
}

fn main() -> io::Result<()> {
    println!("{:?}", grep_streaming("nobody", "poem.txt")?);
    Ok(())
}
```

```text
["I'm nobody! Who are you?", "Are you nobody, too?"]
```

`BufReader::lines()` 每次返回 `io::Result<String>`（会分配新 `String`）。追求更高吞吐的工具（ripgrep）会复用缓冲区、直接在字节上搜索。

### 12.7.5 从标准输入读：让程序能放进管道

Unix 风格的命令行工具在**没给文件参数时从 stdin 读**，这样 `cat poem.txt | minigrep to` 才可用：

```rust,no_run
use std::io::{self, Read};

fn main() -> io::Result<()> {
    // 没有文件参数时从标准输入读：`cat poem.txt | ./x4`
    let mut buf = String::new();
    io::stdin().read_to_string(&mut buf)?;
    println!("读到 {} 行", buf.lines().count());
    Ok(())
}
```

```text
$ cat poem.txt | ./x4
读到 9 行
```

> ⚠️ 坑：从 stdin 读会**阻塞等待输入**，直接在终端里运行会卡住等你输入（`Ctrl-D` 结束）。所以本手册的演示默认**不读 stdin**，只在你显式传入时才读。

## 速查表

| 想做什么 | 写法/关键字 | 见哪一节 |
|---|---|---|
| 读命令行参数 | `env::args().collect::<Vec<String>>()` | 12.1.1 |
| 参数里有非 UTF-8 | `env::args_os()` | 12.1.2 |
| 读环境变量 | `env::var("K")`（`Result`）/ `env::var_os("K")` | 12.1.2、12.5.3 |
| 读整个文件 | `fs::read_to_string(path)?` | 12.2 |
| 配置打包成结构体 | `struct Config { .. }` + `Config::build(..) -> Result` | 12.3.3、12.3.5 |
| 错误收口并退出 | `.unwrap_or_else(\|e\| { eprintln!(..); process::exit(1) })` | 12.3.5 |
| 任意错误类型 | `Result<T, Box<dyn Error>>` + `?` | 12.3.6 |
| 业务拆进库 | `src/lib.rs` + `pub fn run`；`main.rs` 里 `use pkg::..` | 12.3.7 |
| 返回借用输入的切片 | `fn search<'a>(q: &str, c: &'a str) -> Vec<&'a str>` | 12.4.1 |
| 逐行遍历 | `contents.lines()` | 12.4.2 |
| 子串判断 | `line.contains(query)` | 12.4.2 |
| 忽略大小写 | `to_lowercase()` 两边都转 | 12.5.2 |
| 写错误到 stderr | `eprintln!` | 12.6.2 |
| 返回退出码 | `fn main() -> ExitCode` / `process::exit(n)` | 12.7.3 |
| 流式读文件 | `BufReader::new(File::open(p)?).lines()` | 12.7.4 |
| 读标准输入 | `io::stdin().read_to_string(&mut buf)?` | 12.7.5 |
| 用 clap 解析参数 | `#[derive(Parser)] struct Cli` | 12.7.2 |

## 常见编译错误

均为本章各阶段代码的真实报错（节选）。

**E0283：`collect()` 没有类型标注**

```rust,compile_fail,E0283
use std::env;

fn main() {
    let args = env::args().collect();
    dbg!(args);
}
```

```text
error[E0283]: type annotations needed
   --> e1.rs:3:9
    |
  3 |     let args = env::args().collect();
    |         ^^^^               ------- type must be known at this point
    |
    = note: multiple `impl`s satisfying `_: FromIterator<String>` found in the `alloc` crate:
            - impl FromIterator<String> for Box<str>;
            - impl FromIterator<String> for String;
help: consider giving `args` an explicit type
    |
  3 |     let args: Vec<_> = env::args().collect();
```

修：`let args: Vec<String> = ...` 或 `.collect::<Vec<String>>()`。

**E0382：`dbg!(args)` 之后又用 `args`**

```rust,compile_fail,E0382
use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();
    dbg!(args);
    println!("{}", args.len());
}
```

```text
error[E0382]: borrow of moved value: `args`
 --> e2.rs:5:20
  |
4 |     dbg!(args);
  |     ---------- value moved here
5 |     println!("{}", args.len());
  |                    ^^^^ value borrowed here after move
help: consider borrowing instead of transferring ownership
  |
4 |     dbg!(&args);
```

**E0308：`Config::build(args)` 忘了加 `&`**

```rust,compile_fail,E0308
struct Config {
    query: String,
}

impl Config {
    fn build(args: &[String]) -> Config {
        Config { query: args[1].clone() }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let c = Config::build(args);
    println!("{}", c.query);
}
```

```text
error[E0308]: mismatched types
 --> e3.rs:7:27
  |
7 |     let c = Config::build(args);
  |             ------------- ^^^^ expected `&[String]`, found `Vec<String>`
help: consider borrowing here
  |
7 |     let c = Config::build(&args);
```

**E0507：直接从 `Vec` 里把 `String` 搬出来**

```rust,compile_fail,E0507
struct Config {
    query: String,
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let c = Config { query: args[1] };
    println!("{}", c.query);
}
```

```text
error[E0507]: cannot move out of index of `Vec<String>`
 --> e5.rs:4:29
  |
4 |     let c = Config { query: args[1] };
  |                             ^^^^^^^ move occurs because value has type `String`, which does not implement the `Copy` trait
help: you can `clone` the value and consume it, but this might not be your desired behavior
```

这正是书里要 `.clone()` 的原因。第 13 章的迭代器版本改成“取走所有权”（`args.next()`）来避免 `clone`。

**E0277：在返回 `()` 的 `main` 里用 `?`**

```rust,compile_fail,E0277
use std::fs;

fn main() {
    let contents = fs::read_to_string("poem.txt")?;
    println!("{contents}");
}
```

```text
error[E0277]: the `?` operator can only be used in a function that returns `Result` or `Option` (or another type that implements `FromResidual`)
 --> e4.rs:3:50
  |
2 | fn main() {
  | --------- this function should return `Result` or `Option` to accept `?`
3 |     let contents = fs::read_to_string("poem.txt")?;
  |                                                  ^ cannot use the `?` operator in a function that returns `()`
```

修：`fn main() -> Result<(), Box<dyn Error>>`，或者像本章那样把逻辑放进 `run`，在 `main` 里处理。

**E0277：`?` 无法把 `io::Error` 转成 `&'static str`**

```rust,compile_fail,E0277
use std::fs;

fn run() -> Result<(), &'static str> {
    let c = fs::read_to_string("poem.txt")?;
    println!("{c}");
    Ok(())
}

fn main() {
    let _ = run();
}
```

```text
error[E0277]: `?` couldn't convert the error to `&str`
 --> e6.rs:4:43
  |
3 | fn run() -> Result<(), &'static str> {
  |             ------------------------ expected `&str` because of this
4 |     let c = fs::read_to_string("poem.txt")?;
  |             ------------------------------^ the trait `From<std::io::Error>` is not implemented for `&str`
  = note: the question mark operation (`?`) implicitly performs a conversion on the error value using the `From` trait
```

修：把返回类型改成 `Result<(), Box<dyn Error>>`（`io::Error` 实现了 `From` 到它）。这就是 `run` 用 `Box<dyn Error>` 而 `build` 用 `&'static str` 的原因。

**E0106：`search` 返回引用却没标生命周期**——见 12.4.1 的完整报错。

## 动手实验

1. 运行成品，看三种模式：
   ```bash
   cargo run -p lab --bin p03_minigrep -- to lab/src/bin/p03_minigrep/poem.txt
   cargo run -p lab --bin p03_minigrep -- -i to lab/src/bin/p03_minigrep/poem.txt
   IGNORE_CASE=1 cargo run -p lab --bin p03_minigrep -- to lab/src/bin/p03_minigrep/poem.txt
   ```
   对照 12.5.3 的输出。再用 `IGNORE_CASE=0` 试试，确认“只要设置了就算开启”的坑。
2. 不带参数、带不存在的文件各跑一次，`echo $?` 看退出码；再用 `2>/dev/null` 和 `> /tmp/out.txt` 分别重定向，确认 12.6 的“结果走 stdout，错误走 stderr”。
3. `cargo test -p lab --bin p03_minigrep`，然后把 `search.rs` 里的 `contains` 改成 `starts_with`，看哪几个测试失败；改回去。
4. **TDD 练习**：给 `Config` 加一个 `line_numbers: bool` 并支持 `-n`。**先写测试**：在 `config.rs` 的测试里断言 `-n` 被解析；在 `search.rs` 新增一个返回 `Vec<(usize, &str)>` 的函数前，先写它的测试，看它因编译错误（E0425）变红，再实现。
5. 对照 `cargo run -p lab-ext --bin e12_minigrep_clap -- --help`，数一数 clap 版比 `config.rs` 少了多少行；故意把 `count` 的短选项也改成 `n`，跑 `cargo test -p lab-ext --bin e12_minigrep_clap`，看 `cli_definition_is_valid` 如何抓到冲突。
6. 在 `run` 里把 `fs::read_to_string` 换成 12.7.4 的 `BufReader::lines()` 版本，用一个几百 MB 的文件对比内存占用（`/usr/bin/time -l cargo run --release ...` 看 maximum resident set size）。
7. 把 `main` 改成返回 `ExitCode`（12.7.3），错误时返回 `ExitCode::from(2)`，用 `echo $?` 验证。

## 自测题

<details>
<summary>1. `env::args()` 的第 0 个元素是什么？遇到非法 Unicode 参数会怎样？</summary>

第 0 个是程序自身的路径/名字，真正的参数从下标 1 开始。参数含非法 Unicode 时 `env::args()` 会 **panic**；要容错用 `env::args_os()`，它产出 `OsString`。
</details>

<details>
<summary>2. 书里为什么把 `Config::new` 改名为 `Config::build`？</summary>

习惯上 `new` 暗示“不会失败”。这个构造函数可能因为参数不足而返回 `Err`，所以叫 `build`（也常见 `try_new`/`from_*`）。
</details>

<details>
<summary>3. 参数不足时用 `panic!` 有什么问题？应该怎么改？</summary>

`panic!` 表示“程序有 bug”，会输出线程名、文件行号等给程序员看的噪音；用户输入有问题属于**可预期的错误**。应该返回 `Result<Config, &'static str>`，在 `main` 里用 `unwrap_or_else` 打印友好信息并以非 0 退出码退出。
</details>

<details>
<summary>4. `Result<(), Box<dyn Error>>` 里的 `Box<dyn Error>` 是什么意思？为什么 `run` 用它而 `build` 用 `&'static str`？</summary>

`Box<dyn Error>` 是“任意实现了 `Error` 的类型的装箱”，`?` 会通过 `From` 把 `io::Error` 等自动转进去，适合 `run` 里可能出现多种错误的场景。`build` 只有一种固定的、写死的错误信息，`&'static str` 足够；而 `io::Error` 没法自动转成 `&str`（E0277）。
</details>

<details>
<summary>5. 为什么要把逻辑从 `main.rs` 搬进 `lib.rs`？</summary>

`main` 里的代码没法被测试：不能调用它然后比较返回值，二进制 crate 也不能被集成测试 `use`（E0432）。`lib.rs` 里的函数可以写单元测试，也可以被 `tests/` 里的集成测试调用。`main.rs` 只做组装和错误收口。
</details>

<details>
<summary>6. `fn search<'a>(query: &str, contents: &'a str) -> Vec<&'a str>` 里的 `'a` 表达了什么？</summary>

返回的 `Vec` 里每个 `&str` 都借用自 `contents`，所以只要 `contents` 还活着它们就有效；和 `query` 的生命周期无关。不写生命周期会得到 E0106。
</details>

<details>
<summary>7. 为什么错误信息应该用 `eprintln!` 而不是 `println!`？</summary>

`println!` 写 stdout，会被 `> file` 或管道接走，用户在终端看不到错误；`eprintln!` 写 stderr，重定向 stdout 时仍显示在终端。结果归 stdout，诊断归 stderr。
</details>

<details>
<summary>8. `process::exit(1)` 和 `main` 返回 `ExitCode` 有什么区别？</summary>

`process::exit` 立刻终止进程，**栈上变量的 `Drop` 不会运行**（缓冲没刷新、临时文件没清理）。从 `main` 返回 `ExitCode` 则走正常的栈展开，所有局部变量都会 `Drop`。
</details>

<details>
<summary>9. `env::var("IGNORE_CASE").is_ok()` 有哪两个“不严谨”之处？</summary>

(1) 只看是否设置，`IGNORE_CASE=0` 也会开启；(2) 值不是合法 Unicode 时 `env::var` 返回 `Err(NotUnicode)`，被当成“没设置”。想严谨用 `var_os(..).is_some()` 或解析具体的值。
</details>

<details>
<summary>10. `dbg!(args)` 和 `dbg!(&args)` 的区别？</summary>

`dbg!` 接收一个**值**并原样返回它。传 `args` 会把所有权移进宏，之后再用 `args` 报 E0382；传 `&args` 只借用。`dbg!` 输出到 stderr，带文件名和行号。
</details>

## 关键词索引

- `args_os` → 12.1.2
- `Box<dyn Error>` → 12.3.6
- `BufReader`、`lines()`（流式）→ 12.7.4
- `clap`（`Parser`、`#[arg]`）→ 12.7.2
- `collect()` → 12.1.1
- `contains` → 12.4.2
- `dbg!` → 12.1.1
- `env::args` → 12.1.1
- `env::var`、`env::var_os` → 12.1.2、12.5.3
- `eprintln!` → 12.6.2
- `ExitCode` → 12.7.3
- `fs::read_to_string` → 12.2
- `io::stdin().read_to_string` → 12.7.5
- `lines()`（`str::lines`）→ 12.4.2
- `process::exit` → 12.3.5
- `?` 运算符 → 12.3.6
- `to_lowercase` → 12.5.2
- `unwrap_or_else` → 12.3.5
- TDD（测试驱动开发）→ 12.4
- 关注点分离（Separation of Concerns）→ 12.3.1
- 生命周期 `'a`（`search` 的签名）→ 12.4.1

## 扩展阅读

官方：

- [The Book, ch12](https://doc.rust-lang.org/book/ch12-00-an-io-project.html)
- [`std::env` 文档](https://doc.rust-lang.org/std/env/index.html) · [`std::process::ExitCode`](https://doc.rust-lang.org/std/process/struct.ExitCode.html) · [`std::fs`](https://doc.rust-lang.org/std/fs/index.html)
- [Rust Command Line Book](https://rust-cli.github.io/book/)：官方 CLI 工作组写的，涵盖参数解析、退出码、信号、输出格式、测试、打包发布。

社区：

- [`clap`](https://docs.rs/clap) · [`anyhow`](https://docs.rs/anyhow) · [`assert_cmd`](https://docs.rs/assert_cmd) · [`regex`](https://docs.rs/regex) · [`indicatif`](https://docs.rs/indicatif)（进度条，走 stderr）
- [ripgrep 源码](https://github.com/BurntSushi/ripgrep)与作者 BurntSushi 的博客 *ripgrep is faster than {grep, ag, git grep, ucg, pt, sift}*：读它能理解“真正的搜索工具比 minigrep 快在哪”。
