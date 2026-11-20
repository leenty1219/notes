# x04 · 工具链与工作流

> 对应官方：[The Rust Book 附录 D：Useful Development Tools](https://doc.rust-lang.org/book/appendix-04-useful-development-tools.html) ＋ [The Cargo Book](https://doc.rust-lang.org/cargo/) ＋ [rustup Book](https://rust-lang.github.io/rustup/) ＋ [Clippy 文档](https://doc.rust-lang.org/clippy/) ＋ [rustfmt 配置](https://rust-lang.github.io/rustfmt/)
>
> 配套演示：本章没有可运行的 Rust 演示，所有命令都在仓库根目录执行。本仓库的 `lab`、`lab-ext` 两个包用的是同一套工作区配置，见 `Cargo.toml`。
>
> 难度：入门到进阶　阅读时间：约 60 分钟（可按需跳读）

这一章回答三个问题：**装什么、怎么配、怎么发布**。内容按日常流程排列：先搞清楚工具链从哪里来，再看 Cargo 子命令、lint 和格式化配置，最后是 CI、发布和 macOS 通用二进制。

> 本机环境（写作时的实测，决定了哪些命令能直接用）：
> - `rustc 1.97.1`、`cargo 1.97.1`，来自 Homebrew（`/opt/homebrew/Cellar/rust/1.97.1_1`）。
> - **没有 `rustup`**：`which rustup` 找不到。
> - Homebrew 的 `rust` 只装了宿主平台的标准库（`components` 文件里只有一项 `rust-std`），**没有 iOS 目标的标准库**。
> - `cargo --list` 里能看到 `clippy`、`fmt`（rustfmt）、`doc`、`add` 等内置子命令；`cargo-nextest`、`cargo-deny` 等第三方子命令本机**未安装**，相关命令标 `[未验证]`。
> - `/usr/bin/lipo`、`/usr/bin/xcodebuild` 存在（Xcode 命令行工具）。

## 本章你会学到

- rustup 与 Homebrew 的区别，什么时候用哪个
- 工具链 channel（stable / beta / nightly）与 target（编译目标）
- `rust-toolchain.toml` 的写法，以及 Homebrew 环境下它的坑
- Cargo 子命令目录：每个命令做什么、什么时候用
- `rustfmt.toml`、clippy 配置、`[lints]` 表
- rust-analyzer 的配置思路
- `Cargo.lock` 的 git 忽略策略
- GitHub Actions 与 Jenkins 的 CI 模板
- pre-commit 钩子
- workspace 布局
- 依赖卫生：`cargo tree -i`、`cargo update -p`、features
- docs.rs 与发布检查清单
- release 构建，以及用 `lipo` 做 macOS 通用二进制

---

## 1. 工具链从哪里来

### 1.1 rustup 与 Homebrew

| 方式 | 装的是什么 | 优点 | 代价 |
|---|---|---|---|
| **rustup**（官方安装器） | 管理多个 toolchain、组件（rustfmt、clippy、rust-src）和 target（iOS、Android、wasm） | 能随时切换 stable/nightly、按项目锁版本、用 `rustup target add` 加目标 | 多一层代理（`~/.cargo/bin/cargo` 是 rustup 的 shim） |
| **Homebrew**（`brew install rust`） | 单一版本的 rustc、cargo、rustdoc、rustfmt、clippy，安装在 `/opt/homebrew` | 一条命令，和其他 brew 工具统一升级 | 没有 `rustup`，**不能加目标**，`rust-toolchain.toml` 不生效，版本跟着 brew 走 |

Homebrew 的 `rust` formula 只打包宿主平台的 `rust-std`。所以要在 Homebrew 环境下交叉编译到 `aarch64-apple-ios`，必须先换成 rustup。

判断自己用的是哪一种：

```bash
which rustc cargo rustup
rustc -vV          # 看 host 行：宿主三元组，如 aarch64-apple-darwin
rustc --print sysroot
```

`sysroot` 在 `/opt/homebrew/Cellar/...` 下说明是 Homebrew；在 `~/.rustup/toolchains/...` 下说明是 rustup。

### 1.2 要不要换成 rustup

- 只写 macOS 本机程序、不做交叉编译：Homebrew 够用。
- 要做 iOS 静态库、wasm、多目标：换 rustup。

换 rustup 的最小步骤（`[未验证]`：本仓库未执行，以官网当前说明为准）：

```bash
brew uninstall rust                 # 或保留，但要保证 ~/.cargo/bin 在 PATH 前面
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
rustup target add aarch64-apple-ios
```

> ⚠️ 坑：同时装了 Homebrew rust 和 rustup 时，`PATH` 里谁在前面，`cargo` 就是谁。用 `which cargo` 确认。rustup 的 shim 在 `~/.cargo/bin`。

---

## 2. channel、组件与 target

### 2.1 channel

- **stable**：每六周发布一个版本，绝大多数项目用它。
- **beta**：下一个 stable 的预览，用来提前发现回归。
- **nightly**：每晚构建，能用 `#![feature(...)]`。日常开发不建议作为默认。

版本号 `1.97.1` 是 stable 的一次发布。`rustc -V` 能看到版本，`rustc -vV` 能看到 host 三元组和 LLVM 版本。

### 2.2 组件

rustup 下常用组件：

```bash
rustup component add rustfmt clippy rust-analyzer rust-src
```

- `rustfmt`：格式化。
- `clippy`：lint。
- `rust-analyzer`：语言服务器（也可以用 Homebrew 装 `rust-analyzer`，`[未验证]`）。
- `rust-src`：标准库源码，rust-analyzer 跳转到 std 时需要。

Homebrew 环境下 `rustfmt`、`clippy` 已经随 formula 提供，本机 `rustfmt 1.9.0`、`clippy 0.1.97` 可用。

### 2.3 target（编译目标）

target 是三元组 `<arch>-<vendor>-<os>[-<env>]`。常见几个：

| target | 用途 |
|---|---|
| `aarch64-apple-darwin` | 本机 Apple Silicon macOS（本仓库 host） |
| `x86_64-apple-darwin` | Intel Mac，或通用二进制的另一半 |
| `aarch64-apple-ios` | 真机 iPhone/iPad 静态库 |
| `aarch64-apple-ios-sim` | Apple Silicon 上的 iOS 模拟器 |
| `x86_64-apple-ios` | Intel Mac 上的 iOS 模拟器（旧） |
| `wasm32-unknown-unknown` | WebAssembly |

```bash
rustup target list --installed     # 看已装的目标
rustup target add aarch64-apple-ios
cargo build --target aarch64-apple-ios
```

> ⚠️ 坑：`aarch64-apple-ios` 与 `aarch64-apple-ios-sim` 都是 arm64，但是**不同的 target**，链接的 SDK 不同。真机包和模拟器包不能混用。

---

## 3. `rust-toolchain.toml`

放在仓库根目录，rustup 会据此自动选择工具链和组件：

```toml
[toolchain]
channel = "1.97.1"          # 或 "stable"，固定版本更可复现
components = ["rustfmt", "clippy", "rust-analyzer", "rust-src"]
targets = ["aarch64-apple-ios", "aarch64-apple-ios-sim"]
profile = "minimal"         # minimal 不装文档；default 包含 rustfmt/clippy
```

要点：

- `channel` 可以写 `stable`（浮动）或具体版本（固定）。团队协作、CI 建议固定到具体版本，升级时改这一行并单独提交。
- `components`、`targets` 会被 rustup 自动安装。
- 文件本身要提交进 git。

> ⚠️ 坑（Homebrew 环境）：本机的 Homebrew `cargo`/`rustc` **不读取** `rust-toolchain.toml`，因为它没有 rustup 代理。结果是：文件写了，但版本不会切换，`components` 与 `targets` 也不会自动装。要让它生效，先装 rustup。在 Homebrew 下，只能靠 `cargo --version` 人工核对版本是否与文件一致。`[未验证]`：本仓库没有提交 `rust-toolchain.toml`，这里只是写法示例。

---

## 4. Cargo 子命令目录

下面的命令按“日常频率”排列。标 **内置** 的随 cargo 发布，本机可直接用；标 **第三方** 的需要 `cargo install`，本机未安装，标 `[未验证]`。

### 4.1 内置命令（本机 `cargo --list` 可见）

| 命令 | 做什么 | 什么时候用 |
|---|---|---|
| `cargo new` / `cargo init` | 新建包 / 在已有目录初始化 | 开新项目 |
| `cargo check` | 只做类型检查，不生成可执行文件 | 编辑时最快的反馈 |
| `cargo build` | 编译（默认 dev profile） | 本地运行前 |
| `cargo build --release` | 优化编译 | 发布、基准测试 |
| `cargo run -p <包> --bin <名>` | 编译并运行 | 运行本仓库的演示 |
| `cargo test` | 单元、集成、文档测试 | 每次改动后 |
| `cargo bench` | 运行 `#[bench]`（nightly）或 harness=false 的基准 | 性能比较，见 x05 |
| `cargo doc --open` | 生成本地 rustdoc | 查看自己的 API 文档 |
| `cargo clippy` | 运行 clippy lint | 提交前 |
| `cargo fmt` | 调用 rustfmt 格式化 | 提交前 |
| `cargo add` / `cargo remove` | 修改 Cargo.toml 的依赖 | 加依赖（1.62 起内置，不再需要 cargo-edit） |
| `cargo update` | 按 semver 范围刷新 `Cargo.lock` | 想升级依赖时 |
| `cargo tree` | 打印依赖树 | 排查重复依赖、看 feature 来源 |
| `cargo metadata` | 输出 JSON 元数据 | 写脚本、CI 读取包信息 |
| `cargo publish` | 发布到 crates.io | 见第 10 节 |
| `cargo package` | 打出将要发布的 `.crate` 文件 | 发布前检查内容 |
| `cargo clean` | 删除 `target/` | 磁盘不够或怀疑缓存脏了 |
| `cargo locate-project` | 打印 Cargo.toml 路径 | 脚本里定位工作区 |
| `cargo config get` | 读取 `.cargo/config.toml` 的值 | 排查配置覆盖 |

### 4.2 第三方命令（本机未安装，`[未验证]`）

安装方式都是 `cargo install <名字> --locked`。`--locked` 让它使用自己发布时的依赖版本，避免安装失败。

| 命令 | 做什么 | 什么时候用 |
|---|---|---|
| `cargo nextest run` | 更快的测试运行器，失败输出更清楚，支持分组和重试 | 测试多、需要并行和重试时 |
| `cargo watch -x check` | 文件变化时自动执行命令 | 编辑时持续反馈 |
| `cargo expand` | 展开宏（需要 nightly 工具链来展开，`[未验证]`） | 调试 derive 或声明宏 |
| `cargo audit` | 对照 RustSec 数据库检查已知漏洞 | 进 CI，定期执行 |
| `cargo deny` | 检查许可证、重复依赖、禁用的 crate、来源 | 企业合规，多人维护的仓库 |
| `cargo outdated` | 列出有新版本的依赖 | 定期维护 |
| `cargo machete` | 找未使用的依赖 | 瘦身依赖 |
| `cargo bloat --release` | 看二进制里哪个函数/crate 占空间 | 体积优化，见 x05 |
| `cargo llvm-cov` | 基于 LLVM 的代码覆盖率 | 需要覆盖率报告时 |
| `cargo criterion` | 运行 criterion 基准并输出报告 | 配合 criterion 库使用 |
| `cargo ndk` | 为 Android NDK 构建 | Android 交叉编译 |
| `cargo lipo` | 旧的 iOS 通用库工具 | **已过时**，不推荐，用 `xcodebuild -create-xcframework` 代替（见第 12 节） |

> 💡 小知识：`cargo-edit`（提供 `cargo add`）现在已经被内置命令取代，老教程里的 `cargo install cargo-edit` 不再需要。

---

## 5. 格式化：`rustfmt.toml`

rustfmt 读取仓库根目录的 `rustfmt.toml`（或 `.rustfmt.toml`）。stable 版本只支持一部分选项，nightly 才支持的选项在 stable 上会被警告并忽略。

最小配置（只写 stable 支持的、你真的要改的选项）：

```toml
# rustfmt.toml
edition = "2024"
max_width = 100
use_small_heuristics = "Default"
newline_style = "Unix"
```

- `edition` 应与 `Cargo.toml` 的 edition 一致。
- 不要为了“风格”堆很多选项。默认值就是社区共识，改它会让每个人的 diff 不一致。
- 检查不改文件：`cargo fmt --check`。CI 里用它。

> ⚠️ 坑：`imports_granularity`、`group_imports` 等选项只在 nightly 生效。stable 下写了也不起作用，还会有警告。

---

## 6. clippy 配置与 lint 表

### 6.1 两种配置位置

1. **`clippy.toml`**：放阈值和列表，例如：

```toml
# clippy.toml
msrv = "1.85"                 # 最低支持的 Rust 版本，限制用到的 API
too-many-arguments-threshold = 7
```

2. **`Cargo.toml` 的 `[lints]` 表**（Rust 1.74 起稳定）：控制 lint 级别。

```toml
[lints.rust]
unsafe_code = "forbid"
missing_docs = "warn"

[lints.clippy]
pedantic = { level = "warn", priority = -1 }
unwrap_used = "warn"
# 只放一个例外，并写清楚原因
module_name_repetitions = "allow"
```

- `priority` 决定冲突时谁赢：数字小的先被覆盖，所以 `pedantic` 用 `-1`，具体规则写默认 `0`，具体规则覆盖组。
- 工作区里可以用 `[workspace.lints]` 定义一次，子包写 `[lints] workspace = true` 继承。

### 6.2 lint 分组

| 组 | 含义 | 默认级别 |
|---|---|---|
| `clippy::correctness` | 几乎一定是错的 | deny（报错） |
| `clippy::suspicious` | 很可能是错的 | warn |
| `clippy::style` | 写法不地道 | warn |
| `clippy::complexity` | 可以写得更简单 | warn |
| `clippy::perf` | 有性能问题 | warn |
| `clippy::pedantic` | 更严格，有误报 | 默认关闭 |
| `clippy::restriction` | 特定偏好，几乎不应整组开启 | 默认关闭 |
| `clippy::nursery` | 还在完善的 lint | 默认关闭 |
| `clippy::cargo` | 检查 Cargo.toml 元数据 | 默认关闭 |

> 💡 小知识：`restriction` 组里有互相矛盾的规则（例如 `implicit_return` 和 `needless_return`）。只挑单条开，不要整组开。

### 6.3 CI 里的用法

```bash
cargo clippy --all-targets -- -D warnings
```

`-D warnings` 把所有 warning 当成错误。`--all-targets` 连测试和示例一起检查。

本仓库 `lab-ext` 的演示都要求 `cargo clippy -p lab-ext --bin <名字>` 没有 warning。

---

## 7. rust-analyzer 设置

rust-analyzer 是 IDE 后端，VS Code、Neovim、Zed、Xcode 的第三方插件都可以用。

- 安装：`rustup component add rust-analyzer`（rustup 环境），或 `brew install rust-analyzer`（`[未验证]`）。
- 保存时格式化、保存时 clippy 检查，在编辑器里设：

```json
{
  "rust-analyzer.check.command": "clippy",
  "rust-analyzer.check.allTargets": true,
  "rust-analyzer.cargo.features": "all"
}
```

- Cargo 工作区里多个包时，`rust-analyzer.linkedProjects` 指向根 `Cargo.toml`。
- 如果 rust-analyzer 报错 `can't load standard library`，检查 `rust-src` 组件是否安装。Homebrew 环境下它随 formula 提供，`[未验证]`。

> ⚠️ 坑：`rust-analyzer.cargo.features = "all"` 在 feature 很多的仓库里会变慢。遇到卡顿先改回默认。

---

## 8. Git 忽略策略：`Cargo.lock`

规则很简单，但常被误解：

| 包类型 | `Cargo.lock` | 原因 |
|---|---|---|
| 二进制程序、应用、工作区里有可执行文件 | **提交** | 锁定依赖，保证每次构建结果一样 |
| 纯库（只发布到 crates.io） | **不提交**（惯例） | 库的依赖版本由使用者决定，锁文件不生效 |
| 含库也含二进制的仓库 | **提交** | 以可执行文件为准 |

本仓库的 `.gitignore` 只忽略 `target/`，因此 `Cargo.lock` 是被提交的。这符合它包含可执行 demo 的情况。

`.gitignore` 的常见写法：

```gitignore
target/
*.swp
.DS_Store
```

> 💡 小知识：`cargo publish` 不会打包 `Cargo.lock`（库的情况），所以忽略它不影响发布。

---

## 9. CI 模板

### 9.1 GitHub Actions（`[未验证]`：以下 YAML 未在 GitHub 上运行）

```yaml
# .github/workflows/ci.yml
name: ci
on:
  push:
  pull_request:

env:
  CARGO_TERM_COLOR: always
  RUSTFLAGS: "-D warnings"

jobs:
  test:
    runs-on: macos-14
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
        with:
          components: rustfmt, clippy
      - uses: Swatinem/rust-cache@v2
      - run: cargo fmt --all -- --check
      - run: cargo clippy --workspace --all-targets -- -D warnings
      - run: cargo test --workspace
```

- `Swatinem/rust-cache` 缓存 `~/.cargo` 和 `target/`。
- `RUSTFLAGS: "-D warnings"` 让编译器 warning 失败。它也会作用于依赖，若依赖有 warning 会导致失败，遇到时改用 `clippy` 那一步的 `-D warnings`。

### 9.2 Jenkins 片段（`[未验证]`：本仓库的 Jenkinsfile 未查看，以下为通用示例）

```groovy
pipeline {
  agent { label 'macos' }
  stages {
    stage('Precheck') {
      steps {
        sh '''
          export PATH="$HOME/.cargo/bin:/opt/homebrew/bin:$PATH"
          cargo --version
          cargo fmt --all -- --check
          cargo clippy --workspace --all-targets -- -D warnings
          cargo test --workspace
        '''
      }
    }
  }
}
```

- Jenkins 节点的 `PATH` 通常不含 Homebrew，要在脚本里显式加上。
- 对于 Homebrew 环境，`rust-toolchain.toml` 不生效（见第 3 节），所以 CI 上的版本要与开发机对齐，用 `cargo --version` 打印出来核对。

---

## 10. pre-commit

用 `git config core.hooksPath` 指向一个仓库内的 hooks 目录，或用 `pre-commit` 框架。下面是不依赖框架的最小写法：

```bash
#!/usr/bin/env bash
# .githooks/pre-commit（chmod +x 后，git config core.hooksPath .githooks）
set -euo pipefail
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
```

> ⚠️ 坑：pre-commit 里跑完整 `cargo test` 会让每次提交都很慢。只放格式化和 clippy，测试交给 CI。

---

## 11. workspace 布局

本仓库是一个 Cargo workspace，根 `Cargo.toml` 列出成员：

```toml
[workspace]
resolver = "3"
members = ["lab", "lab-ext", "exercises", "solutions", "macro-derive", "macro-demo"]

[workspace.package]
edition = "2024"
version = "0.1.0"
publish = false
```

要点：

- `resolver = "3"` 是 edition 2024 的默认解析器；写在根 `Cargo.toml` 里，所有成员共享。
- 成员用 `version.workspace = true`、`edition.workspace = true` 继承 `[workspace.package]`，避免版本号散落各处。
- 只属于某个包的依赖写在该包的 `Cargo.toml`；多个包共用的依赖可以放 `[workspace.dependencies]`，成员用 `serde = { workspace = true }` 引用。
- 只在 workspace 里运行某个包：`cargo run -p <包名> --bin <名字>`。`-p` 只编译该包和它的依赖，比 `cargo build --workspace` 快。
- 本仓库约定：不要对整个 workspace 做构建，只构建自己要用的 bin。

---

## 12. 依赖卫生

### 12.1 找出谁引入了某个依赖

```bash
cargo tree -i serde            # 反向：谁依赖 serde
cargo tree -d                  # 找出同一个包的多个版本
cargo tree -e features -i tokio   # 看某个 feature 从哪里来
```

`cargo tree -i` 是排查“为什么我的构建里有这个 crate”的主要工具。

### 12.2 升级

```bash
cargo update                   # 把所有依赖刷新到 semver 范围内的最新版本
cargo update -p serde          # 只升级 serde 及其依赖链
cargo update -p serde --precise 1.0.200   # 精确指定版本（回滚时用）
```

- `cargo update` 只改 `Cargo.lock`，不改 `Cargo.toml`。
- 要改范围（例如从 `1` 到 `2`），手改 `Cargo.toml` 再 `cargo update`。`cargo add serde@2` 也可以。

### 12.3 features

- 默认 feature 被启用，除非写了 `default-features = false`。
- 只要一个依赖的任意一处启用了某个 feature，它就对整个构建生效。所以 feature 是**加法的**，不能靠“关掉”来隔离。
- 本仓库的 `lab` 包用 `[features]` 区分 `c14-verbose` 等章节演示，并且 `lab/Cargo.toml` 的注释写明了这些 feature 作用于整个包。

```toml
serde = { version = "1", features = ["derive"] }
tokio = { version = "1", default-features = false, features = ["rt-multi-thread", "macros"] }
```

> 💡 小知识：`cargo tree -e features -i <包>` 能看到哪个依赖把这个 feature 拉进来的，排查“我没开它怎么也有”最快。

### 12.4 清理

- `cargo machete`（第三方，`[未验证]`）找未使用的依赖。
- 每次删 `use` 之后，`cargo clippy` 会提示 `unused import`，但不会提示未使用的 Cargo 依赖。

---

## 13. docs.rs

- crates.io 上发布的包，会在 `docs.rs/<crate名>` 自动生成文档。版本号放在路径里：`docs.rs/serde/1.0.229/serde/`。
- 只写 `docs.rs/<crate>` 时打开的是最新版本。
- docs.rs 构建失败时，包页面会显示 build failed，常见原因是依赖的系统库缺失、或 nightly 特性。
- 自己的库想在 docs.rs 上显示特定 feature 的说明，在 `Cargo.toml` 里加：

```toml
[package.metadata.docs.rs]
all-features = true
rustdoc-args = ["--cfg", "docsrs"]
```

- 在代码里用 `#[cfg_attr(docsrs, doc(cfg(feature = "...")))]` 标注 feature 门控的 API。
- 本地预览 docs.rs 效果：`cargo doc --no-deps --open`。

---

## 14. 发布检查清单

在 `cargo publish` 之前，逐项过一遍：

1. `Cargo.toml` 的 `name`、`version`、`license`（或 `license-file`）、`description`、`repository` 都已填写。
2. `publish = false` 没有误留在要发布的包里（本仓库所有包都是 `publish = false`，不会被误发）。
3. `cargo fmt --all -- --check` 通过。
4. `cargo clippy --all-targets -- -D warnings` 通过。
5. `cargo test` 通过，包括文档测试。
6. `cargo doc --no-deps` 没有 broken intra-doc link 警告。
7. `cargo package --list` 检查将要上传的文件，确认没有密钥、大数据文件、`.DS_Store`。
8. `cargo publish --dry-run` 通过。
9. `CHANGELOG.md` 写了这一版的变化。
10. 版本号按 semver：破坏性改动升主版本（pre-1.0 时 minor 视为破坏性）。
11. git 工作区干净，打好 tag。

> ⚠️ 坑：`cargo publish` 是不可撤回的。只能 `cargo yank` 把版本标记为不推荐，不能删除。所以一定先跑 `--dry-run`。

---

## 15. release 构建

```bash
cargo build --release
```

`[profile.release]` 常用选项：

```toml
[profile.release]
opt-level = 3        # 默认值，3 是最高优化
lto = "thin"         # 跨 crate 优化，编译变慢但体积和速度可能更好
codegen-units = 1    # 减少并行度，换更好的优化
strip = "symbols"    # 去掉符号表，减小体积
panic = "abort"      # 去掉 unwind 代码，但 catch_unwind 失效
```

- 本仓库根 `Cargo.toml` 的 `[profile.dev]` 设 `opt-level = 0`、`debug = true`，这是学习用的配置，release 不受影响。
- 性能数据要在 release 下测，见 x05。

---

## 16. macOS 通用二进制：`lipo`

Apple Silicon 与 Intel 的二进制不能直接互用，通用二进制（universal binary）把两份合成一个文件。

### 16.1 步骤

```bash
# 1. 分别为两个 target 编译（需要 rustup 装好两个 target）
rustup target add x86_64-apple-darwin aarch64-apple-darwin
cargo build --release --target x86_64-apple-darwin
cargo build --release --target aarch64-apple-darwin

# 2. 合并
lipo -create \
  target/x86_64-apple-darwin/release/mytool \
  target/aarch64-apple-darwin/release/mytool \
  -output mytool-universal

# 3. 检查
lipo -info mytool-universal
file mytool-universal
```

`lipo -info` 会列出两个架构：`x86_64 arm64`。

- `lipo` 是 Xcode 命令行工具的一部分，本机 `/usr/bin/lipo` 存在。`[未验证]`：本仓库没有实际生成通用二进制。
- 只能合并**同一平台**的 Mach-O 文件。不能把 iOS 的静态库合进 macOS 通用库。

> 🧠 对比：iOS 不用 `lipo` 合并真机和模拟器（两者 arm64 都一样，但 SDK 不同会冲突）。iOS 用 XCFramework，见第 17 节。

---

## 17. iOS 交叉编译与 XCFramework 入口

这一节只给工具链层面的入口，具体的 Rust 库怎么写见 x03 中 uniffi、cbindgen 的部分。

### 17.1 需要的 target

```bash
rustup target add aarch64-apple-ios aarch64-apple-ios-sim
```

Homebrew 环境下没有这些 target（见第 1 节），必须先换成 rustup。

### 17.2 静态库

在库的 `Cargo.toml` 中：

```toml
[lib]
crate-type = ["staticlib"]
```

编译：

```bash
cargo build --release --target aarch64-apple-ios
# 产物：target/aarch64-apple-ios/release/lib<名字>.a
```

`[未验证]`：以上命令未在本机执行，因为本机没有 iOS 标准库。

### 17.3 打包成 XCFramework

```bash
xcodebuild -create-xcframework \
  -library target/aarch64-apple-ios/release/libmylib.a \
  -library target/aarch64-apple-ios-sim/release/libmylib.a \
  -output MyLib.xcframework
```

- `-library` 的每个参数对应一个平台（真机、模拟器）。
- 同一平台的多个架构需要先用 `lipo` 合并，再传给 `-library`。
- `[未验证]`：`-create-xcframework` 的参数以 `xcodebuild -help` 为准，本机未执行。

> ⚠️ 坑：如果库里有 `uniffi` 或 `cbindgen` 生成的 C 头文件，要用 `-headers <目录>` 一起传入，否则 Swift 侧找不到符号声明。

---

## 速查表

| 想做什么 | 写法 | 见哪一节 |
|---|---|---|
| 看当前 rustc 来源和 host | `rustc -vV`、`rustc --print sysroot` | 1.1 |
| 加一个编译目标 | `rustup target add <三元组>` | 2.3 |
| 固定工具链版本 | `rust-toolchain.toml` 的 `channel` | 3 |
| 查依赖为什么存在 | `cargo tree -i <包>` | 12.1 |
| 只升级一个依赖 | `cargo update -p <包>` | 12.2 |
| 找同一包的多个版本 | `cargo tree -d` | 12.1 |
| 检查格式 | `cargo fmt --all -- --check` | 5 |
| 把 clippy 警告当错误 | `cargo clippy -- -D warnings` | 6.3 |
| 用 `[lints]` 统一 lint | `Cargo.toml` 的 `[lints.clippy]` | 6.1 |
| 发布前预演 | `cargo publish --dry-run` | 14 |
| 合并 macOS 通用二进制 | `lipo -create ... -output ...` | 16 |
| 生成 iOS XCFramework | `xcodebuild -create-xcframework` | 17.3 |

## 常见编译错误

```text
error[E0463]: can't find crate for `core`
  = note: the `aarch64-apple-ios` target may not be installed
  = help: consider downloading the target with `rustup target add aarch64-apple-ios`
```

含义：当前工具链没有该目标的标准库。在 Homebrew 环境下，`rustup target add` 不可用，要先换成 rustup。`[未验证]`：具体提示文字依 rustc 版本而变，以上为典型形式。

```text
warning: unused manifest key: lints.clippy.xxx
```

含义：`[lints]` 表里写了 clippy 不认识的 lint 名字，通常是拼写错误或已改名。

```text
error: failed to select a version for the requirement `serde = "^2"`
```

含义：依赖要求的版本范围在 crates.io 上没有匹配的版本。先用 `cargo search` 或 docs.rs 核对版本号。

## 动手实验

以下实验都在仓库根目录执行，只读，不修改文件：

1. 运行 `rustc -vV`，记下 `host` 行，然后解释它和 `rustc --print sysroot` 输出的关系。
2. 运行 `cargo tree -d`，找出本仓库里有没有同一个包的多个版本。如果有，用 `cargo tree -i <包>@<版本>` 看它是谁拉进来的。
3. 运行 `cargo --list`，对照第 4 节的表，数一数哪些是内置命令、哪些本机没有。
4. 运行 `cargo fmt --all -- --check`，看它输出什么（不要自动格式化，以免改动别人的文件）。

## 自测题

<details>
<summary>1. Homebrew 装的 Rust 能不能加 iOS 目标？为什么？</summary>

不能用 `rustup target add`，因为 Homebrew 没有 rustup。它的 `rust-std` 只打包宿主平台的标准库，所以 `aarch64-apple-ios` 的标准库不存在。要交叉编译，需要改用 rustup。
</details>

<details>
<summary>2. `rust-toolchain.toml` 写了 `channel = "1.97.1"`，在 Homebrew 环境下会生效吗？</summary>

不会。这个文件由 rustup 读取，Homebrew 的 `cargo`、`rustc` 直接使用自己安装的版本。
</details>

<details>
<summary>3. `[lints.clippy] pedantic = "warn"` 与 `pedantic = { level = "warn", priority = -1 }` 有什么区别？</summary>

第二种给组设置了较低的优先级，因此组内同名的具体规则可以用 `priority = 0`（默认值）的写法单独覆盖它。第一种没有优先级，同时写的具体规则与组的顺序不确定。
</details>

<details>
<summary>4. 库的 `Cargo.lock` 要不要提交？</summary>

惯例上不提交，因为库的依赖版本由使用者决定。二进制程序应当提交。本仓库含可执行 demo，所以提交 `Cargo.lock`。
</details>

<details>
<summary>5. 为什么 `cargo lipo` 已过时？合并 iOS 库应该用什么？</summary>

`cargo lipo` 是旧工具，只做 iOS 通用库合并。现在合并真机与模拟器的库，应该用 `xcodebuild -create-xcframework` 生成 XCFramework。
</details>

<details>
<summary>6. `cargo publish` 之后能不能删除版本？</summary>

不能删除，只能用 `cargo yank` 标记为不推荐。所以发布前应先用 `cargo publish --dry-run`。
</details>

<details>
<summary>7. feature 为什么不能靠“关闭”来隔离？</summary>

feature 是加法的。只要依赖图里任何一处启用了某个 feature，它对整个构建都生效。
</details>

## 关键词索引

- `aarch64-apple-ios`：见 2.3、17
- `Cargo.lock`：见 8
- `cargo tree`：见 12.1
- `clippy`：见 6
- `channel`：见 2.1、3
- `dry-run`：见 14
- `feature`：见 12.3
- `Homebrew`：见 1.1
- `lipo`：见 16
- `lints`：见 6.1
- `rustfmt`：见 5
- `rust-toolchain.toml`：见 3
- `rustup`：见 1
- `workspace`：见 11
- `XCFramework`：见 17.3

## 扩展阅读

- [The Cargo Book](https://doc.rust-lang.org/cargo/)：所有子命令和 `Cargo.toml` 字段的权威说明。
- [rustup Book](https://rust-lang.github.io/rustup/)：工具链、组件、target 的管理。
- [Clippy 文档：Lint 列表](https://rust-lang.github.io/rust-clippy/master/index.html)：可以按分组搜索 lint。
- [rustfmt 配置选项](https://rust-lang.github.io/rustfmt/)：标明了哪些选项只在 nightly 生效。
- [RustSec Advisory Database](https://rustsec.org/)：`cargo audit` 使用的漏洞库。
- [docs.rs 构建说明](https://docs.rs/about)：文档构建的环境和 metadata 选项。
- 本仓库的 `docs/x05-debugging-and-performance.md`：profile、release 性能测量。
