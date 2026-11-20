# Rust 学习手册（配套实验室）

这是一套给人看的 Rust 学习资料。节奏和主线跟随官方 *The Rust Programming Language*（中文/英文官方书），但内容更细：补充了官方没讲或讲得很短的部分，社区里大家天天用的 crate 和写法也收进来了。它同时是查询手册：忘了某个特性叫什么、语法怎么写，直接翻对应章节或速查表。

## 从哪里开始

- 第一次学：先看 [docs/learning-path.md](docs/learning-path.md)，按顺序读 ch01 → ch21。
- 只想查东西：看 [docs/cheat-04-i-remember-there-is.md](docs/cheat-04-i-remember-there-is.md)（"我记得有这个功能，但想不起名字"）或 [docs/cheat-01-syntax.md](docs/cheat-01-syntax.md)（语法速查）。
- 不知道该用哪种类型：看 [docs/cheat-02-which-type.md](docs/cheat-02-which-type.md)。
- 术语不熟：看 [docs/cheat-03-glossary.md](docs/cheat-03-glossary.md)。

## 目录结构

| 路径 | 内容 |
| --- | --- |
| `docs/` | 学习文档（Markdown，中文正文，代码保留英文） |
| `lab/` | 只依赖标准库的演示程序，每个 `src/bin/*.rs` 是一个可独立运行的例子 |
| `lab-ext/` | 使用第三方 crate（serde、tokio、clap 等）的演示程序 |
| `macro-derive/`、`macro-demo/` | 过程宏（proc-macro）的定义和使用，必须分成两个 crate |
| `errors/` | 编译错误博物馆：故意写错的代码，以及对应的修正版（`errors/fixed/`） |
| `exercises/`、`solutions/` | 练习题（`todo!()` 留空）和参考答案。先自己做，再对答案 |
| `tools/` | 校验脚本：检查文档代码块和错误博物馆是否真的如描述那样编译或失败 |

## 怎么运行演示

所有命令都在仓库根目录执行。

```bash
# 入门
cargo run -p lab --bin c00_hello

# 某一章的演示（名字以 cNN_ 开头，NN 是章节号）
cargo run -p lab --bin c04_ownership_move

# 大型综合演示（名字以 pNN_ 开头）
cargo run -p lab --bin p04_plugin_inventory

# 第三方库的演示
cargo run -p lab-ext --bin e01_anyhow

# 过程宏
cargo run -p macro-demo
```

列出所有可运行程序：`cargo run -p lab --bin` 会打印可用的 bin 名称（不带参数时 cargo 会列出）。

每个演示文件开头的 `//!` 注释写明了：主题、运行命令、应该观察什么、以及"试着改改"的实验清单。

## 编译错误博物馆怎么用

`errors/` 下的文件不属于任何 Cargo 包，用 rustc 直接编译：

```bash
rustc --edition 2024 --crate-type lib errors/e0382_use_after_move.rs   # 会失败，报 E0382
rustc --edition 2024 --crate-type lib errors/fixed/e0382_use_after_move.rs   # 会通过
```

文件第一行 `// expect: EXXXX` 标明预期的错误码。

## 校验文档和示例

```bash
tools/check_docs.sh     # 对 docs/*.md 中的 rust 代码块运行 rustdoc --test
tools/check_errors.sh   # 检查错误博物馆里每个文件的失败与修正
```

## 环境说明

- 本机的 Rust 来自 Homebrew（`cargo`/`rustc` 1.97.1），没有 rustup。因此没有 `rustup target add`、`rustup component add`，`rust-toolchain.toml` 也不会生效。需要其他 target 时，要么改用 rustup 安装，要么只用本机 target。
- `.cargo/config.toml` 关闭了 HTTP 多路复用并增加了重试次数，原因是本机网络经常出现 `SSL connect error`。
- 所有构建产物默认写入 `target/`（已被 `.gitignore` 忽略）。
- 演示程序不需要交互输入；需要交互的程序通过显式参数启用，不会一运行就阻塞在 stdin。
