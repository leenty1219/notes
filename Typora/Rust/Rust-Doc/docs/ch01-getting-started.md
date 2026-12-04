# 第 1 章 起步(Getting Started)

> 对应官方：[ch01-00 Getting Started](https://doc.rust-lang.org/book/ch01-00-getting-started.html) · [1.1 Installation](https://doc.rust-lang.org/book/ch01-01-installation.html) · [1.2 Hello, World!](https://doc.rust-lang.org/book/ch01-02-hello-world.html) · [1.3 Hello, Cargo!](https://doc.rust-lang.org/book/ch01-03-hello-cargo.html)
>
> 配套演示：
> - `cargo run -p lab --bin c00_hello`
> - `cargo run -p lab --bin c01_hello_anatomy`
> - `cargo run -p lab --bin c01_env_info -- 你好 world`
> - `cargo run -p lab --bin c01_main_exit_code -- --code 42`
>
> 难度：入门 · 阅读时间：约 40 分钟(装好环境的话,这章你其实已经做完一半了)

## 本章你会学到

- Rust 工具链由哪几个程序组成,以及**你这台机器**(Homebrew 装的 Rust,没有 rustup)和官方推荐路线有什么不同
- `fn main`、`println!`、分号、4 个空格缩进:一个 Hello World 里每个字符的含义
- 直接用 `rustc` 编译,和用 `cargo` 管理项目,两者的区别
- `Cargo.toml`、`Cargo.lock`、`target/` 里到底有什么
- `cargo build / run / check / doc`、`--release`,以及什么时候用哪个
- 版次(edition)是什么,`edition = "2024"` 在管什么
- 编译器报错怎么读,`rustc --explain E0xxx` 怎么用
- 编辑器(VS Code + rust-analyzer)怎么配,Xcode 在 Rust 开发里扮演什么角色

## 1.1 安装(Installation)

官方的立场很简单:用 **rustup** 装。rustup 是 Rust 的“版本管理器 + 安装器”,类似 Node 的 nvm、Python 的 pyenv、Ruby 的 rbenv(你机器上有 rbenv)。它负责下载编译器、标准库、cargo 等一整套东西,并且能随时在 stable / beta / nightly、不同版本之间切换。

### 命令行记号(Command Line Notation)

书里以 `$` 开头的行是你要在终端里输入的命令(`$` 本身不用打),不以 `$` 开头的行是上一条命令的输出。本手册沿用这个约定。Windows PowerShell 的提示符用 `>`。

### 在 Linux 或 macOS 上安装 rustup(Installing rustup on Linux or macOS)

官方命令:

```sh
curl --proto '=https' --tlsv1.2 https://sh.rustup.rs -sSf | sh
```

它下载一个脚本并开始安装 rustup,rustup 再去装最新的 stable 工具链。装完后会提示 `Rust is installed now. Great!`。几个细节:

| 东西 | 位置 | 说明 |
|---|---|---|
| `~/.rustup/` | 工具链本体 | 每个版本一个目录:`toolchains/stable-aarch64-apple-darwin/` |
| `~/.cargo/bin/` | `rustc`、`cargo`、`rustup`、`rustfmt` 等的“代理程序” | 安装脚本会把它加进 `PATH`(改你的 `~/.zshenv` / `~/.profile`) |
| `~/.cargo/registry/` | 下载下来的第三方 crate | 所有项目共用 |

rustup 装在 `~/.cargo/bin` 里的 `rustc` 其实只是个“转发器”:它先看当前目录有没有 `rust-toolchain.toml`,再决定调用哪个具体版本的编译器。这就是为什么团队项目里常常提交一个 `rust-toolchain.toml` 来**锁定编译器版本**。

**你还需要一个链接器**(linker),它把编译出的目标文件拼成最终的可执行文件。macOS 上由 Xcode 或 Command Line Tools 提供:

```sh
xcode-select --install
```

> 🧠 对比：Rust 没有自己的链接器(默认调用系统的 `cc`,在 macOS 上就是 Apple clang 这一套)。这和 Go 自带链接器、Swift 随 Xcode 工具链走都不一样。好处是能和 C/ObjC 代码一起链接;坏处是“链接器找不到”这类错误来自系统而不是 Rust。你是 iOS 开发,Xcode 已经装好了,这一步可以跳过。
>
> 实测你这台机器:`xcode-select -p` 返回 `/Applications/Xcode.app/Contents/Developer`,`cc --version` 是 `Apple clang version 21.0.0`,链接器没问题。

### 在 Windows 上安装 rustup(Installing rustup on Windows)

去 <https://www.rust-lang.org/tools/install> 下载 `rustup-init.exe`。安装过程中它会提示装 Visual Studio(Build Tools),因为 Windows 的 MSVC 工具链需要微软的链接器和系统库。你在 Mac 上学习,这一节知道有这回事就行。

### 你的机器:Homebrew 装的 Rust,没有 rustup

> 这一节是本手册专门为你加的。下面所有“实测”都在你这台机器上跑过。

先看现状:

```text
$ which rustc cargo rustup
/opt/homebrew/bin/rustc
/opt/homebrew/bin/cargo
                                   ← rustup 没有输出,说明没装

$ ls -l /opt/homebrew/bin/rustc
... /opt/homebrew/bin/rustc -> ../Cellar/rust/1.97.1_1/bin/rustc

$ rustc --version --verbose
rustc 1.97.1 (8bab26f4f 2026-07-14) (Homebrew)
binary: rustc
commit-hash: 8bab26f4f68e0e26f0bb7960be334d5b520ea452
commit-date: 2026-07-14
host: aarch64-apple-darwin
release: 1.97.1
LLVM version: 22.1.8

$ rustc --print sysroot
/opt/homebrew/Cellar/rust/1.97.1_1

$ ls ~/.rustup
ls: /Users/sui/.rustup: No such file or directory
```

`brew install rust` 装的是一个**固定版本的完整工具链**:rustc、cargo、rustdoc、rustfmt、clippy 都在里面(`cargo --list` 里能看到 `clippy`、`fmt`),所以本手册里所有命令都能用。它和 rustup 路线的差别:

| 能力 | rustup 路线 | 你现在(Homebrew `rust`) |
|---|---|---|
| 升级 | `rustup update` | `brew upgrade rust`(Homebrew 通常会晚官方发布几天) |
| 同时装多个版本 | `rustup toolchain install 1.85.0` | 不行,只有 brew 当前这一个 |
| `rustup override` / `rust-toolchain.toml` 自动切版本 | 支持 | **不支持**。项目里就算有 `rust-toolchain.toml`,你的 cargo 也会无视它 |
| nightly(`cargo +nightly ...`) | 支持 | **不支持**,`+nightly` 语法是 rustup 的代理程序提供的 |
| 加交叉编译目标 `rustup target add aarch64-apple-ios` | 支持 | **不支持**(见下) |
| 加组件 `rustup component add rust-src llvm-tools` | 支持 | 不支持,只有 brew 打包进来的组件 |
| 本地离线文档 `rustup doc` | 支持 | **没有**(实测 sysroot 里没有 `share/doc/rust`) |
| 卸载 | `rustup self uninstall` | `brew uninstall rust` |

最重要的一条是**交叉编译**。实测你的标准库只有一个目标:

```text
$ ls $(rustc --print sysroot)/lib/rustlib
aarch64-apple-darwin   components   etc   rust-installer-version   src
```

`rustc --print target-list` 能列出 322 个目标(其中有 `aarch64-apple-ios`、`wasm32-unknown-unknown`、`x86_64-unknown-linux-gnu`),但**能列出不等于能编**:每个目标需要一份预编译好的标准库,你这里只有 `aarch64-apple-darwin` 那一份。所以:

- 编 Mac 本机程序:没问题,本手册全部内容都够用
- 编 iOS 静态库、WebAssembly、Linux 可执行文件:缺对应的标准库,会报 `error[E0463]: can't find crate for `std``。实测 `rustc --target aarch64-apple-ios main.rs`:

```text
error[E0463]: can't find crate for `std`
  |
  = note: the `aarch64-apple-ios` target may not be installed
  = help: consider downloading the target with `rustup target add aarch64-apple-ios`

error: aborting due to 1 previous error

For more information about this error, try `rustc --explain E0463`.
```

注意它的建议(`rustup target add ...`)在你这里**执行不了**,因为没有 rustup。

> ⚠️ 坑：看到别人教程里写 `rustup target add wasm32-unknown-unknown`,在你这里会得到 `command not found: rustup`。这不是你操作错了,是 Homebrew 版本没有 rustup。

另外两个实测发现,和写代码关系很大:

- `$(rustc --print sysroot)/lib/rustlib/src/rust/library` 存在,说明**标准库源码在本机**。rust-analyzer 点“跳转到定义”能直接跳进 `std` 源码,编译报错里也会出现这些路径(你在本章的“常见编译错误”里会看到 `/opt/homebrew/Cellar/rust/1.97.1_1/lib/rustlib/src/rust/library/...`)。
- `rust-analyzer` 没装(`which rust-analyzer` 无输出)。`brew info rust-analyzer` 显示它是单独的 formula,见本章“编辑器”一节。

**什么时候该切到 rustup?** 下面任意一条成立就值得切:

1. 要做 iOS / Android / WebAssembly / Linux 交叉编译(你以后写 iOS 用的 Rust 静态库,大概率会遇到)
2. 项目要求 nightly(某些宏展开、性能分析工具)
3. 团队用 `rust-toolchain.toml` 锁版本,你需要自动对齐
4. 想试 beta 版提前发现兼容性问题

**怎么切(以下步骤没有在你机器上执行,标记 `[未验证]`):** Homebrew 的 `rustup` formula 是 keg-only,**与 `rust` 冲突**(`brew info rustup` 里明确写着 “because it conflicts with rust”),而且“不再提供 `rustup-init`”。所以做法是:

```sh
# [未验证] 以下命令都不会自动执行,看懂再逐条自己跑
brew uninstall rust                      # 先去掉冲突方
brew install rustup                      # keg-only:不会被链接进 /opt/homebrew/bin
# 把下面这行加到 ~/.zshrc,让 rustup 进 PATH:
export PATH="$(brew --prefix rustup)/bin:$PATH"
rustup default stable                    # 首次会下载安装 stable 工具链
rustup target add aarch64-apple-ios wasm32-unknown-unknown
```

或者走官方脚本(会写入 `~/.cargo`、`~/.rustup`,并改你的 shell 配置):`curl --proto '=https' --tlsv1.2 https://sh.rustup.rs -sSf | sh`。官方脚本在检测到已有的 Rust 安装时会先提示冲突,最干净的做法同样是先 `brew uninstall rust`。

> 💡 小知识：两种路线可以不冲突地共存吗?技术上可以(把 `~/.cargo/bin` 放在 `/opt/homebrew/bin` 前面),但你会不断问自己“现在到底是哪个 rustc 在跑”。用 `which rustc` 和 `rustc --version --verbose` 里的 `(Homebrew)` 字样来确认。新手建议二选一。

> 🔍 想不起名字时：keg-only(Homebrew 术语,装了但不链接到 `/opt/homebrew/bin`)、toolchain(工具链)、`rust-toolchain.toml`(项目内锁版本)、`rustup show`(查看当前生效的工具链)、`cargo +nightly`(rustup 才有的版本前缀)。

### 故障排查(Troubleshooting)

检查是否装好:

```sh
rustc --version
```

应该看到形如 `rustc x.y.z (abcabcabc yyyy-mm-dd)` 的输出。你的实际输出是 `rustc 1.97.1 (8bab26f4f 2026-07-14) (Homebrew)`,最后的 `(Homebrew)` 就是来源标记。

如果提示 `command not found`,说明 `PATH` 里没有 Rust 的目录:`echo $PATH` 看看有没有 `/opt/homebrew/bin`(Homebrew 路线)或 `~/.cargo/bin`(rustup 路线)。另外还有两个常见问题:

- **链接错误**(`linker `cc` not found`,`ld: library not found for -lSystem`):装/更新 Command Line Tools:`xcode-select --install`,升级 macOS 之后常需要重装。
- **证书/网络错误**:下载 crate 时 `SSL connect error` 之类,多半是代理或网络环境问题,重试,或者给 cargo 配镜像(见 [ch14](ch14-cargo-and-crates-io.md))。

遇到问题的求助渠道:官方 [Rust Users Forum](https://users.rust-lang.org/)、Discord、Reddit r/rust;中文社区有 [Rust 语言中文社区](https://rustcc.cn/)。

### 更新与卸载(Updating and Uninstalling)

- rustup 路线:`rustup update` 更新,`rustup self uninstall` 卸载
- 你的 Homebrew 路线:`brew upgrade rust` 更新,`brew uninstall rust` 卸载。本手册按 1.97.1 验证,新版本向后兼容,但编译器报错的措辞可能略有差异

> 💡 小知识：Rust 每 6 周发一个新的 stable 版本(1.97 之类),并且承诺“**稳定性保证**”:能在旧版本编译的代码,新版本一般都能编译。出过破坏性变化的地方,靠“版次”(见 1.3 的 `edition`)隔离。

### 阅读本地文档(Reading the Local Documentation)

rustup 路线下 `rustup doc` 会在浏览器里打开离线文档(标准库 API、The Book、Rust by Example 等)。**你的机器没有这个命令**(没有 rustup,也没有 `share/doc/rust`)。替代方案:

| 想看什么 | 做法 |
|---|---|
| 标准库 API | 在线:<https://doc.rust-lang.org/std/>。搜索栏按 `S` 键聚焦,支持按类型签名搜索(例如 `Vec<T> -> Option<T>`) |
| 你自己项目及依赖的 API | `cargo doc --open`,在本机生成文档并打开(实测可用,见 1.3) |
| 标准库源码 | 本机已有:`$(rustc --print sysroot)/lib/rustlib/src/rust/library/`,编辑器里“跳转到定义”即可 |
| 第三方 crate 的文档 | <https://docs.rs/crate名> |
| 某个错误码的解释 | `rustc --explain E0384`(离线可用,下文详述) |

> 🛠️ 社区实践：遇到陌生类型,社区的第一反应不是搜博客,而是打开 docs.rs / std 文档读**方法列表和示例**。Rust 的文档注释里的代码都是能编译的测试(第 3 章 3.4 节讲 `///`),质量很高。

### 使用文本编辑器和 IDE(Using Text Editors and IDEs)

官方不指定编辑器,只有一个关键词:**rust-analyzer**。它是 Rust 的语言服务器(LSP),提供补全、跳转、重构、内联类型提示、实时报错。几乎所有编辑器的 Rust 支持都建立在它上面。

你有 VS Code(`/Applications/Visual Studio Code.app`),推荐配置:

1. 安装扩展 **rust-analyzer**(发布者 `rust-lang`)。扩展自带语言服务器的二进制,不需要另外装
2. 用 VS Code 打开**仓库根目录**(`/Users/sui/Documents/Rust`),它会识别 Cargo workspace
3. 调试:装 **CodeLLDB** 扩展(`vadimcn.vscode-lldb`),在 `main` 函数左侧点“Debug”小按钮即可断点调试(调试专题见 [x05](x05-debugging-and-performance.md))
4. 想在终端里也能用 rust-analyzer(给 Neovim、Zed、Helix 等):`brew install rust-analyzer`(`brew info` 显示它是 bottled 的稳定版 formula,`[未验证]` 已安装行为)

> 🧠 对比：**Xcode 不是 Rust 的开发环境。** Xcode 对 Rust 没有原生支持(没有语法高亮之外的补全和构建系统集成)。你需要的只是 Xcode 附带的 **Command Line Tools**(clang 链接器和系统 SDK),也就是上文装的那些;写代码不需要打开 Xcode。如果你以后把 Rust 编译成静态库给 iOS App 用,做法是在 Xcode 工程里加一个 Run Script Build Phase 调 `cargo build --target aarch64-apple-ios`(这又回到上面的交叉编译:需要切到 rustup 路线),或者用 [cargo-xcode](https://crates.io/crates/cargo-xcode) 之类工具生成 Xcode 工程。
>
> 其他选择:JetBrains **RustRover**(独立 IDE,个人非商用免费),**Zed**(内置 rust-analyzer),Neovim / Helix。对 iOS 开发者来说,体验最接近 Xcode 的是 RustRover,但 VS Code + rust-analyzer 是社区最主流的组合。

> 🛠️ 社区实践：几乎所有 Rust 项目都在保存时自动运行 `rustfmt` 格式化(VS Code 里开 “Format On Save”),并在 CI 里跑 `cargo clippy -- -D warnings`。所以别和格式化器争论缩进和花括号位置,**Rust 的风格是统一的**。

### 离线使用这本书(Working Offline with This Book)

官方这一节讲怎样提前下载依赖,断网后也能跑书里用到第三方 crate 的示例。核心做法:

```sh
cargo new get-dependencies
cd get-dependencies
cargo add rand@0.9      # 本手册的 lab-ext 用 0.9;官方书现在用 0.10(见第 2 章的说明)
```

这会把依赖下载进 `~/.cargo/registry`(**所有项目共用**),之后在任何项目里给 cargo 命令加 `--offline` 就只用本地缓存:

```sh
cargo build --offline
cargo build --locked     # 不允许修改 Cargo.lock
cargo build --frozen     # = --locked + --offline
```

(这三个选项都在 `cargo build --help` 里确认过。)本仓库的 `lab-ext` 依赖已经被缓存过,`cargo run -p lab-ext ...` 通常不需要网络。

## 1.2 Hello, World!

传统:学新语言先让它打印 `Hello, world!`。

### 项目目录设置(Project Directory Setup)

Rust 不关心你的代码放哪。官方建议在家目录建一个 `projects` 目录。本手册的所有代码都在 `/Users/sui/Documents/Rust`。想从零练习的话:

```sh
mkdir -p ~/projects/hello_world
cd ~/projects/hello_world
```

### Rust 程序基础(Rust Program Basics)

新建 `main.rs`(Rust 源文件扩展名是 `.rs`,多个单词的文件名用下划线:`hello_world.rs`,不用驼峰也不用连字符),写入:

```rust
fn main() {
    println!("Hello, world!");
}
```

编译并运行(macOS / Linux):

```sh
rustc main.rs
./main
```

实测输出(在你的机器上):

```text
$ rustc main.rs
$ ls -la
-rwxr-xr-x  1 sui  wheel  431976 Nov 17 10:13 main
-rw-r--r--  1 sui  wheel      45 Nov 17 10:13 main.rs
$ ./main
Hello, world!
```

注意几点:`rustc` 一步生成了一个**独立可执行文件** `main`(没有扩展名,Windows 上是 `main.exe`);45 字节的源码变成了约 430 KB 的程序,因为标准库的一部分(输出、panic 处理、栈展开……)被静态链接进去了。

### Rust 程序的解剖(The Anatomy of a Rust Program)

逐个符号拆开:

```rust
fn main() {
    println!("Hello, world!");
}
```

| 片段 | 是什么 | 要点 |
|---|---|---|
| `fn` | 关键字:声明函数(function) | Swift 是 `func`,Go 是 `func`,Python 是 `def` |
| `main` | 函数名。**可执行程序的入口,固定叫这个名字** | 每个可执行(binary)crate 必须有且只有一个 |
| `()` | 参数列表,这里没有参数 | 命令行参数不通过 `main` 参数传,用 `std::env::args()` |
| `{ ... }` | 函数体。**花括号必须有**,不能像 C 那样省略 | 左花括号和函数声明在同一行,中间一个空格 |
| 4 个空格 | 缩进 | 社区统一用 4 个空格,不用 tab。`rustfmt` 会自动整理 |
| `println!` | **宏**(macro)调用。名字末尾的 `!` 就是标志 | 宏不是函数:它在编译期展开成别的代码,参数个数、语法可以不受函数规则限制 |
| `"Hello, world!"` | 字符串字面量 | 类型是 `&'static str`(第 4 章讲) |
| `;` | 结束一条语句 | 绝大多数行以分号结尾 |

为什么 `println!` 要做成宏?因为它的格式串 `"{}"` 在**编译期**检查:占位符个数、类型是否可显示,出错直接编译失败,而不是像 C 的 `printf` 那样运行时出怪事。函数做不到“参数个数不固定,而且按格式串检查类型”。(第 20 章讲怎么自己写宏。)

> ⚠️ 坑：忘了 `!`。写成 `println("hi")` 会得到:
>
> ```rust,compile_fail,E0423
> fn main() {
>     println("Hello");
> }
> ```
>
> ```text
> error[E0423]: expected function, found macro `println`
>  --> e0423.rs:2:5
>   |
> 2 |     println("Hello");
>   |     ^^^^^^^ not a function
>   |
> help: use `!` to invoke the macro
>   |
> 2 |     println!("Hello");
>   |            +
> ```
>
> 编译器直接告诉你该加 `!`。以后看到类似“expected function, found macro”,就是这个问题。

> ⚠️ 坑：漏掉分号。同一块里前一条语句没有分号,会得到(实测):
>
> ```text
> error: expected `;`, found `println`
>  --> t_semi_missing.rs:2:18
>   |
> 2 |     println!("a")
>   |                  ^ help: add `;` here
> 3 |     println!("b");
>   |     ------- unexpected token
> ```
>
> 这里连“在哪里补”都指出来了。**最后一行可以不写分号**(那是“返回值表达式”,第 3 章 3.3 节细讲)。

> 🧠 对比：
> - **C / C++**:`int main(int argc, char *argv[])`,用返回值当退出码。Rust 的 `main` 默认返回 `()`,想要退出码见下面的 `ExitCode`
> - **Java**:`public static void main(String[] args)` 必须在类里。Rust 没有“必须写在类里”的要求,函数是顶层的
> - **Go**:`package main` + `func main()`,很像
> - **Swift**:`@main` 属性,或顶层代码(脚本模式,`main.swift`)。Rust 没有顶层可执行语句,必须写在 `fn main` 里
> - **Objective-C**:`int main(int argc, const char * argv[]) { @autoreleasepool { ... } }`。Rust 不需要 autorelease pool,因为没有垃圾回收也没有引用计数(默认)
> - **Python**:`if __name__ == "__main__":` 在 Rust 里对应的就是 `fn main`,不用写守卫

关于格式化:`rustfmt` 随工具链安装(你机器上 `rustfmt --version` 是 1.9.0)。`rustfmt main.rs` 或者 `cargo fmt` 就能把代码整理成标准风格。

### 编译与运行(Compilation and Execution)

Rust 是**预先编译**(ahead-of-time compiled)语言:先 `rustc` 编译成机器码,再运行。得到的可执行文件可以拷给没装 Rust 的同架构同系统的机器直接运行(标准库已经静态链接进去)。

> 🧠 对比：这和 Python / JS(解释执行,需要运行时)、Java(字节码 + JVM)都不同,和 C / C++ / Go / Swift 类似。区别于 C 的是:编译器会检查内存安全。

动手:

```sh
cargo run -p lab --bin c01_hello_anatomy
```

这个演示把上表里每个概念都跑了一遍(`print!` 不换行、`eprintln!` 写 stderr、转义和原始字符串、字面花括号)。输出节选(实测):

```text
[步骤1] Hello, world!
[步骤2] Rust 很有趣
[步骤3] 我是 stderr 输出(用 2>/dev/null 可以把我藏起来)
[步骤4] 1 + 2 = 3
[步骤5] 第一行
        第二行(前面的空格也会被输出)
[步骤6] 这是一句很长的话,我被拆成了两行源码,但输出还是一行。
[步骤7] 制表符	后面 | 引号 " | 反斜杠 \
[步骤8] 路径 C:\Users\me\new 里的 \n 不会换行
[步骤8] 带引号的原始字符串:"hello"
[步骤9] 字面花括号:{} 和 {x},占位符:42
[步骤10] main 结束,进程退出码是 0
```

输出宏家族:

| 宏 | 写到哪 | 换行 | 用途 |
|---|---|---|---|
| `println!` | stdout | 加 | 日常输出 |
| `print!` | stdout | 不加 | 提示符、进度条 |
| `eprintln!` | stderr | 加 | 错误、日志。重定向 `> out.txt` 时不会混进数据 |
| `eprint!` | stderr | 不加 | 同上 |
| `format!` | 返回 `String` | 不加 | 构造字符串,不打印 |
| `write!` / `writeln!` | 任意 `fmt::Write` / `io::Write` | 后者加 | 写进字符串、文件、网络流 |
| `dbg!` | stderr | 加 | 调试:连同文件名和行号一起打印表达式及其值(第 3 章 3.4) |

> 💡 小知识：`print!` 之后如果不换行,输出可能卡在缓冲区里不显示(stdout 在终端是行缓冲)。需要立刻显示时用 `std::io::Write::flush(&mut std::io::stdout())`。这个会在第 2 章的猜数字里碰到。

#### `main` 的另外几种写法

`main` 的返回类型不一定是 `()`。可以返回 `Result` 或者 `ExitCode`,这样能控制程序的**退出码**:

```rust,no_run
use std::process::ExitCode;

fn main() -> ExitCode {
    println!("出错了,用退出码 2 退出");
    ExitCode::from(2)
}
```

`main` 返回 `Err` 时,Rust 会往 stderr 打印 `Error: <Debug 格式>` 并以退出码 1 结束。panic 的退出码固定是 101。`c01_main_exit_code` 把这三种全演示了(实测):

```text
$ target/debug/c01_main_exit_code --err
[步骤1] 收到的参数:["--err"]
[步骤2] 即将返回 Err,Rust 会打印 `Error: ...` 并以退出码 1 结束
Error: ParseIntError { kind: InvalidDigit }
exit=1

$ target/debug/c01_main_exit_code --code 42
exit=42

$ target/debug/c01_main_exit_code --panic
thread 'main' (1833920) panicked at lab/src/bin/c01_main_exit_code.rs:56:13:
故意的 panic,用来演示退出码 101
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
exit=101
```

> 💡 小知识：panic 信息里的 `thread 'main' (1833920)` 带上了线程 id,这是新版本编译器的格式;旧教程里只有 `thread 'main'`。

> 🛠️ 社区实践：命令行工具的 `main` 通常写成 `fn main() -> anyhow::Result<()>`(第三方库 `anyhow`,见 [ch09](ch09-error-handling.md) 和 [x03](x03-community-crates.md)),这样每个 `?` 都能把错误直接冒泡出来,退出码自动是 1。

> 🔍 想不起名字时：程序入口 = entry point = `fn main`;退出码 = exit code = `std::process::ExitCode` / `std::process::exit(n)`;“命令行参数”= `std::env::args()`(`c01_env_info` 演示)。

## 1.3 Hello, Cargo!

**Cargo** 是 Rust 的构建系统 + 包管理器 + 一大堆工具的入口。它负责编译你的代码、下载并编译依赖库(依赖也叫 **crate**)、跑测试、生成文档、发布。**几乎所有 Rust 项目都用 Cargo**,所以后面章节都假设你在用它。

> 🧠 对比：Cargo 一个工具顶下面这些东西:iOS 世界的 Xcode 构建系统 + SwiftPM + CocoaPods;C++ 世界的 CMake + vcpkg/conan;JS 的 npm + webpack 的一部分;Python 的 pip + venv + setuptools。**一个命令统一**,是 Rust 开发体验好的主要原因之一。

确认 Cargo 装了:

```sh
cargo --version
```

你的输出:`cargo 1.97.1 (c980f4866 2026-06-30) (Homebrew)`。

### 用 Cargo 创建项目(Creating a Project with Cargo)

```sh
cargo new hello_cargo
cd hello_cargo
```

实测输出和生成的文件:

```text
$ cargo new hello_cargo
    Creating binary (application) `hello_cargo` package
note: see more `Cargo.toml` keys and their definitions at https://doc.rust-lang.org/cargo/reference/manifest.html

$ find . -path ./.git -prune -o -type f -print | sort
./.gitignore
./Cargo.toml
./src/main.rs
```

两个文件加一个目录:`Cargo.toml`(项目配置)、`src/main.rs`(代码)、`.gitignore`(里面只有一行 `/target`)。同时初始化了一个 Git 仓库(如果你已经在某个 Git 仓库里则不会再 `git init`;用 `--vcs none` 可以关掉)。

`Cargo.toml` 的内容:

```toml
[package]
name = "hello_cargo"
version = "0.1.0"
edition = "2024"

[dependencies]
```

TOML(Tom's Obvious, Minimal Language)是 Cargo 的配置格式,类似 INI / YAML 但更简单。逐行看:

| 行 | 含义 |
|---|---|
| `[package]` | 一个**表头**(section):下面几行配置“这个包本身” |
| `name` | 包名。`cargo run` 会生成同名可执行文件。包名里的 `-` 在代码里会被写成 `_` |
| `version` | 版本号,遵循 SemVer(`主.次.补丁`) |
| `edition` | **版次**,决定用哪一版 Rust 语法规则。下文详述 |
| `[dependencies]` | 依赖表。空的,第 2 章会往里加 `rand` |

还可以写的常用键(现在不需要,认识一下):

```toml
[package]
name = "hello_cargo"
version = "0.1.0"
edition = "2024"
rust-version = "1.85"          # 最低支持的 Rust 版本,低于它 cargo 会拒绝构建
description = "一句话介绍"
license = "MIT OR Apache-2.0"
authors = ["你 <you@example.com>"]
publish = false                # 防止误发布到 crates.io(本仓库就是这样设置的)

[dependencies]
rand = "0.9"                   # 版本要求,后面“Cargo.lock”一节解释
serde = { version = "1", features = ["derive"] }

[dev-dependencies]             # 只在测试/示例里用的依赖
proptest = "1"

[profile.release]              # 构建配置,见下文
lto = true
```

`src/main.rs` 就是一份 Hello World:

```rust
fn main() {
    println!("Hello, world!");
}
```

**约定:源码放在 `src/` 里,项目根目录放 README、LICENSE、配置文件等和代码无关的东西。**

#### 把已有项目转成 Cargo 项目:`cargo init`

`cargo new` 是“新建目录 + 初始化”,`cargo init` 是“在**当前目录**初始化”。官方说:把已有代码移进 `src/`,再 `cargo init` 生成 `Cargo.toml`。实测:当目录里已有一个 `main.rs`(没放进 `src/`)时:

```text
$ ls
main.rs
$ cargo init
    Creating binary (application) package
$ cat Cargo.toml
[package]
name = "existing"
version = "0.1.0"
edition = "2024"

[dependencies]

[[bin]]
name = "existing"
path = "main.rs"
```

cargo 看到根目录里有 `main.rs`,就自动写了 `[[bin]]` 指向它。更规范的做法仍然是 `mkdir src && mv main.rs src/`。

#### `cargo new` 的常用选项

| 命令 | 效果 |
|---|---|
| `cargo new name` | 可执行项目(`src/main.rs`) |
| `cargo new name --lib` | 库项目(`src/lib.rs`,带一个示例函数 `add` 和一个测试) |
| `cargo new name --vcs none` | 不初始化 Git |
| `cargo new name --edition 2021` | 指定版次 |
| `cargo new name --name other` | 目录名和包名不同 |
| `cargo init` | 在当前目录初始化(可用 `--lib`) |

库项目(实测)生成的 `src/lib.rs`:

```rust
pub fn add(left: u64, right: u64) -> u64 {
    left + right
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = add(2, 2);
        assert_eq!(result, 4);
    }
}
```

> 🧠 对比：`cargo new` 相当于 Xcode 的“New Project”向导,但产出只有几个文本文件,没有 `.xcodeproj` 这种需要合并冲突的二进制/半二进制文件。

### 构建与运行 Cargo 项目(Building and Running a Cargo Project)

```text
$ cargo build
   Compiling hello_cargo v0.1.0 (/private/tmp/.../hello_cargo)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.25s

$ ./target/debug/hello_cargo
Hello, world!
```

`cargo build` 把可执行文件放在 `target/debug/hello_cargo`(不是当前目录)。第一次构建还会生成 `Cargo.lock`。

更常用的是 `cargo run`:编译(如果需要)+ 运行,一条命令:

```text
$ cargo run
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.00s
     Running `target/debug/hello_cargo`
Hello, world!
```

如果源码没改,cargo 知道不用重新编译,直接运行(上面看到的 `0.00s`)。改了源码才会再出现 `Compiling` 行。

`cargo check` 只检查能不能编译,**不生成可执行文件**,比 `build` 快得多:

```text
$ cargo check
    Checking hello_cargo v0.1.0 (/private/tmp/.../hello_cargo)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.05s
```

> 💡 小知识：`cargo check` 快,是因为跳过了 LLVM 优化和机器码生成(这两步占编译时间的大头),只做类型检查和借用检查。Rust 的编译错误几乎都是这两步发现的,所以**写代码时反复 `cargo check`,要运行时才 `cargo run`**。rust-analyzer 在后台做的就是类似的事。

小结:

| 命令 | 做什么 | 什么时候用 |
|---|---|---|
| `cargo new` / `cargo init` | 创建项目 | 开新项目 |
| `cargo build` | 编译到 `target/debug/` | 想拿到可执行文件 |
| `cargo run` | 编译 + 运行 | 日常迭代 |
| `cargo check` | 只检查,不生成产物 | 边写边验证 |
| `cargo build --release` | 带优化编译到 `target/release/` | 发布、性能测试 |
| `cargo test` | 运行测试 | 第 11 章 |
| `cargo doc --open` | 生成并打开文档 | 看依赖的 API |
| `cargo fmt` | 格式化(调用 rustfmt) | 提交前 |
| `cargo clippy` | 更严格的代码检查(lint) | 提交前 |
| `cargo clean` | 删除 `target/` | 清理磁盘、排查奇怪的缓存问题 |
| `cargo add` / `cargo remove` | 在 `Cargo.toml` 里加/删依赖 | 第 2 章 |
| `cargo update` | 升级 `Cargo.lock` 里的依赖版本 | 第 2 章 |
| `cargo tree` | 打印依赖树 | 看依赖从哪来 |
| `cargo fix` | 自动应用编译器建议(含版次迁移) | 升级版次时 |

(以上命令名都在你机器的 `cargo --list` 里确认过,共 48 项,含别名 `b`/`c`/`r`/`t`/`d`。)

传参数给你自己的程序:`--` 后面的内容属于程序,不属于 cargo:

```sh
cargo run -p lab --bin c01_env_info -- 你好 world 123
```

#### 项目文件夹里多出来的东西:`Cargo.lock` 与 `target/`

`Cargo.lock`(没有依赖时很短,实测):

```toml
# This file is automatically @generated by Cargo.
# It is not intended for manual editing.
version = 4

[[package]]
name = "hello_cargo"
version = "0.1.0"
```

有依赖时,它记录**每个依赖的精确版本、来源和校验和**。本仓库根目录的 `Cargo.lock` 里,`rand` 的条目长这样:

```toml
[[package]]
name = "rand"
version = "0.9.5"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "b9ef1d0d795eb7d84685bca4f72f3649f064e6641543d3a8c415898726a57b41"
dependencies = [
 "rand_chacha",
 "rand_core 0.9.5",
]
```

`Cargo.toml` 写的是“**我想要什么范围**”(`rand = "0.9"` 意味着 0.9.0 到 <0.10.0 的任何版本),`Cargo.lock` 记的是“**实际用了哪个**”(0.9.5)。所以:

- 不要手改 `Cargo.lock`
- **可执行程序(binary)要提交** `Cargo.lock` 进版本库,保证每个人、每台 CI 机器构建出的是同一份依赖
- 库(library)是否提交有争议,现在官方的建议也倾向于提交,方便 CI 复现
- 想升级依赖:`cargo update`(只在 `Cargo.toml` 允许的范围内升)

> 💡 小知识：你会在本仓库的 `Cargo.lock` 里同时看到 `rand 0.9.5` 和 `rand 0.10.4`。两个**不兼容**的主版本可以共存在同一个依赖图里(各自编译一份),而 C/C++ 的链接器世界基本做不到。这也是 SemVer 里 `0.x` 之间的小版本升级可能破坏 API、需要分开的原因。

`target/` 目录的结构(实测,`cargo build` 和 `cargo build --release` 之后):

```text
target/
├── CACHEDIR.TAG          ← 告诉备份工具“别备份我”
├── .rustc_info.json      ← 缓存的 rustc 版本信息
├── debug/                ← cargo build 的产物
│   ├── hello_cargo       ← 可执行文件(434 672 字节)
│   ├── hello_cargo.d     ← 依赖信息(给构建系统用)
│   ├── deps/             ← 编译中间产物、各依赖的 .rlib
│   ├── build/            ← build.rs 构建脚本的产物
│   ├── examples/         ← cargo build --examples 的产物
│   ├── incremental/      ← 增量编译缓存
│   └── .fingerprint/     ← 判断“要不要重编”的指纹
└── release/              ← cargo build --release 的产物(结构同上)
    └── hello_cargo       ← 431 264 字节
```

整个 `target/` 可以随时 `cargo clean` 删掉,不会丢任何东西(只是下次要重新编译)。它**绝对不要提交**进 Git(`cargo new` 生成的 `.gitignore` 已经排除了)。随着依赖增多,`target/` 会涨到几个 GB。

> 🛠️ 社区实践：想让几个项目共用一个 `target/` 来省磁盘、省编译时间,设环境变量 `CARGO_TARGET_DIR`。本手册的验证命令都用 `export CARGO_TARGET_DIR=/tmp/...` 避免多人同时构建时互相等锁(你会看到 `Blocking waiting for file lock on package cache`/`build directory`,那就是多个 cargo 进程在争同一个目录)。

### 发布构建(Building for Release)

```sh
cargo build --release
```

```text
   Compiling hello_cargo v0.1.0 (/private/tmp/.../hello_cargo)
    Finished `release` profile [optimized] target(s) in 0.20s
```

产物在 `target/release/`。**两个构建配置**(profile)的区别:

| | `dev`(默认,`cargo build`) | `release`(`--release`) |
|---|---|---|
| 优化等级 `opt-level` | 0(不优化,编译快) | 3(全力优化,编译慢) |
| 调试信息 `debug` | 有(能下断点、看变量) | 无 |
| 整数溢出检查 `overflow-checks` | **开**(溢出直接 panic) | 关(悄悄回绕) |
| `debug_assertions`(`debug_assert!`) | 开 | 关 |
| 提示信息 | `[unoptimized + debuginfo]` | `[optimized]` |

跑 benchmark 或者估算性能时**一定要用 `--release`**。Rust 的 debug 构建可以比 release 慢 10 到 100 倍,因为迭代器、泛型等“零成本抽象”在没优化时是真的有成本的。

> ⚠️ 坑：在 debug 里测出“Rust 好慢”是新手常见的误会。性能测试永远用 `cargo run --release`。

`c01_env_info` 演示可以直接看出区别:

```sh
cargo run -p lab --bin c01_env_info              # 构建模式: debug(未优化,带溢出检查)
cargo run -p lab --release --bin c01_env_info    # 构建模式: release(已优化,默认不检查溢出)
```

> 🛠️ 社区实践：想让 release 更小/更快,在 `Cargo.toml` 里调配置:
>
> ```toml
> [profile.release]
> lto = true            # 链接时优化(慢编译,更快更小)
> codegen-units = 1     # 并行度换优化质量
> strip = true          # 去掉符号表,体积大减
> panic = "abort"       # panic 直接终止而不展开栈,体积更小(但 catch_unwind 失效)
> ```
>
> 本仓库根 `Cargo.toml` 里有一段 `[profile.dev]`(`opt-level = 0`、`debug = true`),写的就是学习用的 debug 配置。**profile 只能写在 workspace 根的 `Cargo.toml` 里**,子 crate 里写会被忽略并警告。

### 利用 Cargo 的约定(Leveraging Cargo's Conventions)

简单项目里 Cargo 看起来和直接 `rustc` 差别不大,但项目一大(多个文件、依赖)优势就出来了。要接手任何别人的 Rust 项目,三条命令:

```sh
git clone <地址>
cd <项目>
cargo build
```

Cargo 靠**目录约定**识别你的项目,不用配置文件里逐一声明:

| 路径 | 含义 |
|---|---|
| `src/main.rs` | 可执行 crate 的根 |
| `src/lib.rs` | 库 crate 的根 |
| `src/bin/*.rs` | 额外的可执行程序,每个文件一个。**本仓库的 `lab/src/bin/c01_xxx.rs` 就是这样来的** |
| `src/bin/foo/main.rs` | 多文件的额外可执行程序 |
| `tests/*.rs` | 集成测试(第 11 章) |
| `examples/*.rs` | 示例程序,`cargo run --example name` |
| `benches/*.rs` | 基准测试 |
| `build.rs` | 构建脚本:编译前先运行的 Rust 程序,可生成代码、链接 C 库 |

> 🛠️ 社区实践：多个相关 crate 放进同一个 **workspace**(根 `Cargo.toml` 里写 `[workspace] members = [...]`),共享 `Cargo.lock` 和 `target/`。你正在用的这个仓库就是:`lab`、`lab-ext` 等是成员。在 workspace 里要用 `-p 包名` 指定运行哪个成员:`cargo run -p lab --bin c01_env_info`。(详见 [ch14](ch14-cargo-and-crates-io.md)。)

#### 版次(Edition)

`edition = "2024"` 这行容易被忽略,但它很重要。

**版次是 Rust 引入“破坏性语法变化”又不破坏旧代码的办法。** 每隔几年发一个新版次(2015、2018、2021、2024),新版次可以改关键字、改语法、改某些默认行为。**每个 crate 自己声明用哪个版次,不同版次的 crate 可以互相依赖、互相调用**。

| 版次 | 代表性变化 |
|---|---|
| 2015 | 1.0 的原始语法 |
| 2018 | `async`/`await` 成为关键字,`dyn Trait` 语法,模块路径规则简化 |
| 2021 | 闭包精确捕获,`array.into_iter()` 按值,`TryFrom` / `TryInto` 进 prelude |
| 2024 | `gen` 成为保留关键字,`unsafe extern`、`if let` 临时变量作用域变化、`impl Trait` 捕获规则变化,`let` 链(`if let ... && ...`) 可用,`static mut` 引用被拒绝 |

> 🧠 对比：像 Swift 的语言模式(Swift 5 mode / Swift 6 mode),或者 C++ 的 `-std=c++17/20`。区别是 Rust 的版次**按 crate 声明**,并且保证跨版次互操作。

注意 `cargo new` 在 1.97.1 上默认写 `edition = "2024"`(实测),要求编译器至少 1.85。你机器是 1.97.1,所以没问题。

升级旧项目版次用 `cargo fix --edition`,再把 `Cargo.toml` 里的 `edition` 改掉。完整版次变更见 [x07](x07-editions-and-new-features.md)。

> 🔍 想不起名字时:“版次”在英文里就是 edition(不是 version、不是 epoch);`rust-version` 是“最低支持的编译器版本”,和 `edition` 是两回事。

#### 生成并阅读文档:`cargo doc --open`

```sh
cargo doc --open
```

它会为你的包**以及全部依赖**生成 HTML 文档(来自代码里的 `///` 注释),放进 `target/doc/`,并在浏览器里打开。实测在 `hello_cargo` 里(`--no-deps` 只文档化自己):

```text
 Documenting hello_cargo v0.1.0 (/private/tmp/.../hello_cargo)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1m 46s
   Generated /private/tmp/.../hello_cargo/target/doc/hello_cargo/index.html
```

(那个 1 分 46 秒是当时有别的 cargo 进程占着锁,正常情况下是 1 秒左右。)注意:你机器**没有离线版 `std` 文档**,生成的页面里指向标准库的链接会跳到 <https://doc.rust-lang.org/std/> 在线页面,需要联网。

## 怎么读编译器的错误信息

学 Rust,**读错误信息是第一技能**。Rust 编译器的错误信息被公认为业内最好的,但你需要知道每一块是什么。拿官方书的第一个编译错误当例子:

```rust,compile_fail,E0384
fn main() {
    let x = 5;
    println!("The value of x is: {x}");
    x = 6;
    println!("The value of x is: {x}");
}
```

编译器实际输出(实测):

```text
error[E0384]: cannot assign twice to immutable variable `x`
 --> e0384.rs:4:5
  |
2 |     let x = 5;
  |         - first assignment to `x`
3 |     println!("The value of x is: {x}");
4 |     x = 6;
  |     ^^^^^ cannot assign twice to immutable variable
  |
help: consider making this binding mutable
  |
2 |     let mut x = 5;
  |         +++

error: aborting due to 1 previous error

For more information about this error, try `rustc --explain E0384`.
```

从上到下:

1. **`error[E0384]`**:严重级别 + **错误码**。错误码是稳定的,可以搜索,可以用 `rustc --explain` 查
2. **`cannot assign twice to immutable variable `x``**:一句话说明问题
3. **` --> e0384.rs:4:5`**:位置,`文件:行:列`。点击(在编辑器里)可跳转
4. **带行号的代码片段**:`^^^^^` 标出出错的地方(主标签),`-` 标出相关的辅助位置(“first assignment to `x`”)。**这里说的是:x 第一次赋值在第 2 行,你在第 4 行又赋了一次**
5. **`help:`** 建议怎么改,`+++` 表示“在这里插入这几个字符”。很多错误编译器直接给出了可以复制的修复
6. 末尾 **`For more information ...`**:提示你运行 `rustc --explain E0384`

### `rustc --explain E0xxx`:离线的错误百科

```sh
rustc --explain E0384
```

会打印这个错误码的详细解释:一个错误示例、原因、几种修复方式,全部离线可用。(本机实测输出开头是 `An immutable variable was reassigned.`,后面带完整例子。)对不熟悉的错误码,第一步就是这个。

> 💡 小知识：`cargo` 和 `rustc` 的输出略有区别。`cargo build` 的错误开头会多一行 `Compiling xxx`,位置用相对 `Cargo.toml` 的路径(`src/main.rs:4:5`),结尾多一行 `error: could not compile `xxx` (bin "xxx") due to 1 previous error`。

读错误时的几条经验:

- **永远从第一个错误开始修**,后面的错误经常是它连带出来的(修完再编译,常常一串错误一起消失)
- **读 `help:` 和 `note:`**,很多时候答案就在那里。但也别盲目照做:`help` 是机械的建议,不一定符合你的设计
- 警告(`warning:`)不会让编译失败,但**不要攒着**。`warning: unused variable` 往往是真 bug 的前兆。本手册的每个演示都要求零警告
- 看不懂就缩小:把出错的代码缩成最小例子,放进 [Rust Playground](https://play.rust-lang.org/) 反复试验(别人也能看到,方便求助)
- 报错里经常出现 `/opt/homebrew/Cellar/rust/1.97.1_1/lib/rustlib/src/rust/library/...` 之类的路径:那是标准库源码里的位置,表示“要求来自标准库的这个方法/trait”,点进去读它的文档注释,常常能直接搞懂为什么

> 🛠️ 社区实践：`cargo check` 的输出可以配合 `bacon`(`cargo install bacon`)这类工具,在另一个终端窗口里持续显示最新的错误列表,保存即刷新,比反复敲命令爽得多。`cargo clippy` 是“更严格的 `cargo check`”,常被设为提交前必过的检查。(见 [x04](x04-toolchain-and-workflow.md)。)

## 总结(Summary)

- 官方路线:rustup 装工具链;你的路线:Homebrew `rust` 1.97.1,够用,但没有 `rustup target add`、`+nightly`、`rust-toolchain.toml`、`rustup doc`
- Hello World:`fn main` + 宏 `println!`;`rustc` 直接编译得到独立可执行文件
- 项目用 Cargo:`cargo new / build / run / check / build --release`;`Cargo.toml` 配置,`Cargo.lock` 锁版本,`target/` 放产物(不提交)
- 版次(`edition = "2024"`)是兼容性隔离机制
- 编译错误:错误码 + 位置 + 标签 + help;`rustc --explain E0xxx` 查百科

下一章用一个完整的小游戏把这些串起来:[第 2 章 猜数字](ch02-guessing-game.md)。想先系统学语法的话可以先去 [第 3 章](ch03-common-concepts.md)。

## 速查表

| 想做什么 | 写法/关键字 | 见哪一节 |
|---|---|---|
| 检查有没有装 Rust | `rustc --version`、`cargo --version` | 故障排查 |
| 看当前 rustc 的详细来源 | `rustc --version --verbose` | 你的机器 |
| 看标准库装了哪些目标 | `ls $(rustc --print sysroot)/lib/rustlib` | 你的机器 |
| 更新 Rust | `brew upgrade rust` / `rustup update` | 更新与卸载 |
| 查错误码 | `rustc --explain E0384` | 怎么读编译器的错误信息 |
| 直接编译单个文件 | `rustc main.rs` | Rust 程序基础 |
| 新建项目 | `cargo new name` / `cargo new name --lib` | 用 Cargo 创建项目 |
| 在已有目录初始化 | `cargo init` | 用 Cargo 创建项目 |
| 编译 / 运行 / 只检查 | `cargo build` / `cargo run` / `cargo check` | 构建与运行 |
| 带优化 | `cargo build --release`、`cargo run --release` | 发布构建 |
| 给程序传参数 | `cargo run -- a b c` | 构建与运行 |
| 在 workspace 里选包 | `cargo run -p 包名 --bin 程序名` | 利用 Cargo 的约定 |
| 生成文档 | `cargo doc --open` | 生成并阅读文档 |
| 离线构建 | `cargo build --offline` | 离线使用这本书 |
| 不改 `Cargo.lock` | `cargo build --locked` | 离线使用这本书 |
| 清理产物 | `cargo clean` | 构建与运行 |
| 返回退出码 | `fn main() -> ExitCode` | Rust 程序基础 |
| 读环境变量 / 命令行参数 | `std::env::var` / `std::env::args` | `c01_env_info` |

## 常见编译错误

| 错误 | 含义 | 最小触发 | 修复 |
|---|---|---|---|
| `E0423` expected function, found macro `println` | 把宏当函数调用,漏了 `!` | `println("x");` | 写成 `println!("x");` |
| `E0601` `main` function not found in crate `xxx` | 可执行 crate 缺 `fn main` | 文件里只有 `fn mian() {}` | 改对函数名;库 crate 应该用 `--crate-type lib` 或放在 `lib.rs` |
| `error: expected `;`, found `println`` | 语句之间漏分号 | `println!("a")` 后面直接跟下一条语句 | 补 `;` |
| `E0384` cannot assign twice to immutable variable | 给不可变变量再次赋值 | `let x = 5; x = 6;` | `let mut x = 5;` |
| `E0433` cannot find type `ExitCode` in this scope | 没 `use` 就用类型 | `let c = ExitCode::SUCCESS;` | 加 `use std::process::ExitCode;` |
| `E0277` the `?` operator can only be used in a function that returns `Result` or `Option` | `main` 返回 `()` 却用了 `?` | `fn main() { let n: i32 = "x".parse()?; }` | 把 `main` 改成 `-> Result<(), Box<dyn Error>>` |
| `error: environment variable `NOT_EXIST` not defined at compile time` | `env!` 在编译期读环境变量,没设置 | `env!("NOT_EXIST")` | 设置变量,或改用 `option_env!`/运行期的 `std::env::var` |
| 链接阶段 `linker `cc` not found` | 没有 C 编译器/链接器 | 全新系统 | `xcode-select --install` |

每个错误的真实输出(来自本机实测)如下。

**E0423**:

```rust,compile_fail,E0423
fn main() {
    println("Hello");
}
```

```text
error[E0423]: expected function, found macro `println`
 --> e0423.rs:2:5
  |
2 |     println("Hello");
  |     ^^^^^^^ not a function
  |
help: use `!` to invoke the macro
  |
2 |     println!("Hello");
  |            +
```

**E0601**(`mian`):

```text
error[E0601]: `main` function not found in crate `e0601`
 --> e0601.rs:3:2
  |
3 | }
  |  ^ consider adding a `main` function to `e0601.rs`
```

**E0433**:

```rust,compile_fail,E0433
fn main() {
    let c = ExitCode::SUCCESS;
}
```

```text
error[E0433]: cannot find type `ExitCode` in this scope
 --> e0433.rs:1:21
  |
1 | fn main() { let c = ExitCode::SUCCESS; }
  |                     ^^^^^^^^ use of undeclared type `ExitCode`
  |
help: consider importing this struct
  |
1 + use std::process::ExitCode;
  |
```

**E0277**(`?` 用在返回 `()` 的 `main`):

```rust,compile_fail,E0277
fn main() {
    let n: i32 = "x".parse()?;
}
```

```text
error[E0277]: the `?` operator can only be used in a function that returns `Result` or `Option` (or another type that implements `FromResidual`)
 --> e0277_q.rs:1:37
  |
1 | fn main() { let n: i32 = "x".parse()?; }
  | ---------                           ^ cannot use the `?` operator in a function that returns `()`
  | |
  | this function should return `Result` or `Option` to accept `?`
  |
help: consider adding return type
  |
1 | fn main() -> Result<(), Box<dyn std::error::Error>> { let n: i32 = "x".parse()?;     Ok(())
  |           +++++++++++++++++++++++++++++++++++++++++                                  ++++++
```

**`env!` 变量不存在**:

```text
error: environment variable `NOT_EXIST` not defined at compile time
 --> envmissing.rs:1:28
  |
1 | fn main() { println!("{}", env!("NOT_EXIST")); }
  |                            ^^^^^^^^^^^^^^^^^
  |
  = help: use `std::env::var("NOT_EXIST")` to read the variable at run time
```

## 动手实验

1. **跑 Hello 家族**。依次运行:
   - `cargo run -p lab --bin c00_hello`
   - `cargo run -p lab --bin c01_hello_anatomy`,然后分别加 `2>/dev/null` 和 `1>/dev/null` 看 stdout / stderr 的区别
   - 打开 `lab/src/bin/c01_hello_anatomy.rs`,按文件顶部“试着改改”逐条制造错误:去掉 `!`(E0423)、改名 `mian`(E0601)、删掉一个分号
2. **看 debug 与 release**。运行 `cargo run -p lab --bin c01_env_info` 和 `cargo run -p lab --release --bin c01_env_info`,对比“构建模式”和可执行文件路径(注意:第二条会把整个 `lab` 的依赖按 release 编译一遍,第一次会慢一点)
3. **传参数与环境变量**。`cargo run -p lab --bin c01_env_info -- 你好 world 123`,再试 `MY_NAME=Ferris cargo run -p lab --bin c01_env_info`
4. **退出码**。先 `cargo build -p lab --bin c01_main_exit_code`,然后直接运行产物(路径在你的 `CARGO_TARGET_DIR` 或仓库 `target/debug/` 下),带 `--err`、`--code 42`、`--panic`,每次后面敲 `echo $?`
5. **自己建一个 Cargo 项目**。在 `/tmp` 下 `cargo new hello_cargo`,依次跑 `cargo build`、`cargo run`、`cargo check`、`cargo build --release`,用 `ls -la target/debug target/release` 对比两个可执行文件的大小(实测 Hello World 里相差很小,因为没有什么可优化的)
6. **读错误**。把上面的 E0384 例子敲进去,逐块对应本章的 6 点说明,再运行 `rustc --explain E0384`
7. **检查你的工具链**。运行 `rustc --print sysroot`,`ls $(rustc --print sysroot)/lib/rustlib`,确认你机器上只有 `aarch64-apple-darwin` 一个目标

## 自测题

1. `println!` 末尾的 `!` 表示什么?为什么 `println!` 不能做成普通函数?

<details>
<summary>答案</summary>

`!` 表示这是**宏调用**。宏在编译期展开,可以接受可变数量的参数,并在编译期检查格式串里的占位符和参数类型是否匹配。普通函数做不到“参数个数不固定且按格式串检查类型”。
</details>

2. `rustc main.rs` 和 `cargo build` 的区别是什么?什么时候必须用 Cargo?

<details>
<summary>答案</summary>

`rustc` 只编译一个文件(及其模块);`cargo` 读取 `Cargo.toml`,处理依赖下载与编译、配置(profile)、目录约定、测试、文档等。只要用到第三方 crate、多个目标或需要测试,就必须用 Cargo。
</details>

3. `cargo build` 和 `cargo check` 的主要区别?为什么写代码时常用后者?

<details>
<summary>答案</summary>

`cargo check` 只做类型检查与借用检查,不生成机器码和可执行文件,所以快得多。Rust 的编译错误绝大多数在这个阶段就能发现,所以边写边 `cargo check` 反馈更快。
</details>

4. 为什么性能测试要加 `--release`?debug 构建和 release 构建还有哪些行为差异?

<details>
<summary>答案</summary>

release 开启优化(`opt-level = 3`),debug 不优化(`opt-level = 0`),Rust 的抽象(迭代器、泛型)在没优化时会慢很多。另外 debug 开启整数溢出检查和 `debug_assert!`,release 默认关闭(溢出时回绕)。debug 有调试信息,release 没有。
</details>

5. `Cargo.toml` 和 `Cargo.lock` 各记录什么?哪个要提交到 Git?`target/` 呢?

<details>
<summary>答案</summary>

`Cargo.toml` 记录项目元数据和**依赖的版本范围**,手写;`Cargo.lock` 记录**实际解析出的每个依赖的精确版本和校验和**,cargo 生成。可执行项目应提交两个文件;`target/` 是构建产物,**不提交**(`.gitignore` 里已排除)。
</details>

6. 你这台机器上执行 `rustup target add aarch64-apple-ios` 会发生什么?原因和解决办法?

<details>
<summary>答案</summary>

会得到 `command not found: rustup`,因为你的 Rust 来自 Homebrew 的 `rust` formula,没有 rustup。该 formula 只带了 `aarch64-apple-darwin` 的标准库,无法交叉编译。要交叉编译,需要先 `brew uninstall rust`,再装 rustup(`brew install rustup` 并把 `$(brew --prefix rustup)/bin` 放进 `PATH`,或用官方脚本)。这些切换步骤本章标为 `[未验证]`。
</details>

7. `edition = "2024"` 是什么意思?它和 `rust-version` 有什么区别?

<details>
<summary>答案</summary>

`edition` 指定该 crate 使用哪一版 Rust 的语法/语义规则(2015、2018、2021、2024),用来在不破坏旧代码的前提下做破坏性更新,不同版次的 crate 可以互相依赖。`rust-version` 是该 crate 要求的**最低编译器版本**,低于它 cargo 会拒绝构建。
</details>

8. 编译器报 `error[E0384]` 时,你应该怎么利用 `rustc --explain`?

<details>
<summary>答案</summary>

运行 `rustc --explain E0384`,得到该错误码的离线解释,包括典型错误示例和几种修复方式(加 `mut`,或用新的 `let` 遮蔽)。报错信息末尾的 “For more information about this error, try `rustc --explain E0384`” 就是在提示这个。
</details>

9. 让程序以退出码 3 结束,`main` 怎么写?`main` 返回 `Err` 时退出码是多少?panic 呢?

<details>
<summary>答案</summary>

`fn main() -> std::process::ExitCode { ExitCode::from(3) }`。返回 `Err(e)` 时 Rust 会把 `Error: {e:?}` 打印到 stderr,退出码 1;panic 的退出码是 101。
</details>

10. 在编辑器里想跳进 `std` 的源码,你机器上需要额外装东西吗?

<details>
<summary>答案</summary>

不需要装标准库源码:`$(rustc --print sysroot)/lib/rustlib/src/rust/library/` 已经存在(实测),rust-analyzer 能直接跳进去。需要的是 rust-analyzer 本身(VS Code 扩展自带,或 `brew install rust-analyzer`)。
</details>

## 关键词索引

| 术语 | 说明 | 章节 |
|---|---|---|
| `.gitignore` | `cargo new` 生成,内容 `/target` | 用 Cargo 创建项目 |
| `[dependencies]` | `Cargo.toml` 的依赖表 | 用 Cargo 创建项目 |
| `[profile.*]` | 构建配置(dev / release) | 发布构建 |
| `[[bin]]` | `Cargo.toml` 里显式声明可执行目标 | 用 Cargo 创建项目 |
| `--offline` / `--locked` / `--frozen` | cargo 的离线与锁定选项 | 离线使用这本书 |
| `--release` | 带优化的构建 | 发布构建 |
| `Cargo.lock` | 锁定的精确依赖版本 | 构建与运行 |
| `Cargo.toml` | 项目清单文件 | 用 Cargo 创建项目 |
| `cargo add / remove / update / tree / fix / clean / doc / fmt / clippy` | 常用子命令 | 构建与运行 |
| `cargo build / run / check / new / init` | 核心子命令 | 用 Cargo 创建项目、构建与运行 |
| `cc` | 默认链接器入口 | 在 Linux 或 macOS 上安装 rustup |
| crate | 编译单元/包的最小单位 | 用 Cargo 创建项目 |
| `dbg!` | 调试打印宏 | Hello World |
| edition | 版次 | 利用 Cargo 的约定 |
| `eprintln!` / `eprint!` | 写 stderr 的宏 | 编译与运行 |
| `env!` / `option_env!` | 编译期读环境变量 | `c01_env_info` |
| `ExitCode` | 进程退出码类型 | Rust 程序基础 |
| `fn main` | 程序入口 | Rust 程序的解剖 |
| keg-only | Homebrew 的“不链接”安装方式 | 你的机器 |
| macro(宏) | 名字以 `!` 结尾的调用 | Rust 程序的解剖 |
| `print!` / `println!` | 标准输出宏 | Rust 程序的解剖 |
| profile | 构建配置集合 | 发布构建 |
| `rust-analyzer` | 语言服务器 | 使用文本编辑器和 IDE |
| `rust-toolchain.toml` | rustup 的项目内版本锁定文件 | 在 Linux 或 macOS 上安装 rustup |
| `rust-version` | 最低编译器版本 | 利用 Cargo 的约定 |
| `rustc --explain` | 离线错误码解释 | 怎么读编译器的错误信息 |
| `rustfmt` | 官方格式化工具 | Rust 程序的解剖 |
| `rustup` | 工具链管理器 | 1.1 |
| `src/bin/` | 额外可执行程序目录 | 利用 Cargo 的约定 |
| `std::env::args` | 命令行参数 | `c01_env_info` |
| SemVer | 语义化版本 | 构建与运行 |
| `target/` | 构建产物目录 | 构建与运行 |
| TOML | Cargo 的配置格式 | 用 Cargo 创建项目 |
| workspace | 多个 crate 共享构建的组织方式 | 利用 Cargo 的约定 |

## 扩展阅读

官方:

- [The Rust Programming Language 第 1 章](https://doc.rust-lang.org/book/ch01-00-getting-started.html)
- [The Cargo Book](https://doc.rust-lang.org/cargo/)(尤其是 “Cargo Targets” 和 “Profiles”)
- [rustup 文档:Already installed Rust](https://rust-lang.github.io/rustup/installation/already-installed-rust.html)(Homebrew 与 rustup 共存的官方说明)
- [Rust Edition Guide](https://doc.rust-lang.org/edition-guide/)
- [Rust Compiler Error Index](https://doc.rust-lang.org/error_codes/error-index.html)(和 `rustc --explain` 内容相同)
- [Rust Playground](https://play.rust-lang.org/)

社区:

- [rust-analyzer 手册](https://rust-analyzer.github.io/manual.html)
- [Rust by Example 的 Hello World](https://doc.rust-lang.org/rust-by-example/hello.html)
- [bacon](https://dystroy.org/bacon/):后台持续检查
- [cargo-watch](https://crates.io/crates/cargo-watch)(已较少更新,新项目多用 bacon)
- [CodeLLDB](https://marketplace.visualstudio.com/items?itemName=vadimcn.vscode-lldb)
- 本手册相关:[x04 工具链与工作流](x04-toolchain-and-workflow.md)、[x05 调试与性能](x05-debugging-and-performance.md)、[x07 版次与新特性](x07-editions-and-new-features.md)
