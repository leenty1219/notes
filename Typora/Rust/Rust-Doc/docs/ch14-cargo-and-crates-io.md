# 第 14 章：更多关于 Cargo 和 Crates.io

> 对应官方：[ch14-00 More About Cargo and Crates.io](https://doc.rust-lang.org/book/ch14-00-more-about-cargo.html)、[14.1 发布配置](https://doc.rust-lang.org/book/ch14-01-release-profiles.html)、[14.2 发布到 Crates.io](https://doc.rust-lang.org/book/ch14-02-publishing-to-crates-io.html)、[14.3 工作空间](https://doc.rust-lang.org/book/ch14-03-cargo-workspaces.html)、[14.4 cargo install](https://doc.rust-lang.org/book/ch14-04-installing-binaries.html)、[14.5 自定义命令](https://doc.rust-lang.org/book/ch14-05-extending-cargo.html)；另参考 [The Cargo Book](https://doc.rust-lang.org/cargo/)
>
> 配套演示：
> - `cargo run -p lab --bin c14_profiles`（再加 `--release` 对比）
> - `cargo run -p lab --bin c14_doc_comments`
> - `cargo run -p lab --bin c14_reexport`
> - `cargo run -p lab --bin c14_features`（试 `--features c14-verbose`、`--features c14-all`）
> - `cargo run -p lab --bin c14_cfg_and_env`
> - 沙盒（本章里的 `/tmp` 命令，可原样重打）：`art` 库、`add` 工作空间、`cargo-hello`、`build.rs`
>
> 难度：入门 → 进阶（后半段 Cargo.toml 全解剖偏进阶）；阅读时间：约 90 分钟（当手册查的话每次 2 分钟）

写 iOS 的时候，你每天打交道的是 Xcode 的 Build Settings、Scheme、SPM 的 `Package.swift`、CocoaPods 的 `Podfile` 和一堆 Run Script。Rust 把这些全部收进一个工具：`cargo`，一个文件：`Cargo.toml`。第 1 章你已经会 `cargo new/build/run`，这一章把 Cargo 的「剩下 80%」补齐：发布配置、文档、发布到 crates.io、工作空间、安装二进制、自定义子命令，再加上官方书没讲、但日常天天用的东西（features、`[lints]`、`build.rs`、`.cargo/config.toml`……）。

## 本章你会学到

- dev 与 release 两个 profile 到底差在哪，怎么改（`opt-level`、`lto`、`panic`、`strip`……）
- 文档注释 `///` 与 `//!`，`# Examples/Panics/Errors/Safety` 约定，文档测试
- 用 `pub use` 把深层内部结构整理成好用的公共 API
- crates.io 账号、token、元数据、`cargo publish`、`cargo yank`、semver 什么算破坏性变更
- 工作空间：一个 `Cargo.lock`、一个 `target/`、多个包；`[workspace.dependencies]` / `[workspace.package]` / `[workspace.lints]`
- `cargo install`、`~/.cargo/bin`、`--path/--git/--locked/--force`
- `cargo-xxx` 自定义子命令的原理
- 完整的 Cargo.toml 解剖、features、`cfg`、`build.rs`、`.cargo/config.toml`、环境变量、镜像、`cargo vendor`、MSRV

> 💡 小知识：本章所有 `/tmp` 沙盒命令都实际跑过（cargo 1.97.1，macOS arm64）。引用的输出是真实输出；网络相关的内容（真正上传、`cargo search`）标注了 `[未验证]`。

---

## 14.1 通过发布配置（Release Profiles）自定义构建

**是什么**：profile 是一组编译器参数的命名预设。`cargo build` 用 `dev`，`cargo build --release` 用 `release`。

**为什么存在**：开发时要「编译快、能调试」，发布时要「运行快、体积小」，这两个目标矛盾，所以分成两套。对应到 Xcode：Debug / Release 两个 Build Configuration，Optimization Level 一个 `-Onone`，一个 `-O`。

两个 profile 的默认值（精选项）：

| 设置 | dev | release | 含义 |
|---|---|---|---|
| `opt-level` | `0` | `3` | 优化级别 0/1/2/3，还有 `"s"`、`"z"`（偏小体积） |
| `debug` | `true` | `false` | 生成调试符号 |
| `debug-assertions` | `true` | `false` | 开启 `debug_assert!` 与 `cfg(debug_assertions)` |
| `overflow-checks` | `true` | `false` | 整数溢出 panic（关掉就静默回绕） |
| `lto` | `false` | `false` | 链接时优化（跨 crate 内联） |
| `panic` | `"unwind"` | `"unwind"` | `"abort"` 更小更快，但不能 `catch_unwind` |
| `codegen-units` | `256` | `16` | 并行代码生成单元，越小优化越好、编译越慢 |
| `incremental` | `true` | `false` | 增量编译 |
| `strip` | `"none"` | `"none"` | `"symbols"`/`"debuginfo"` 去符号 |

> 💡 小知识：`debug = true` 对应 `debug = 2`（完整调试信息）。`strip` 默认 `"none"`，但如果 `debug = false`，Cargo 会剥离调试信息。具体以你的 cargo 版本[文档](https://doc.rust-lang.org/cargo/reference/profiles.html)为准。

### 看见差异：运行 c14_profiles

```bash
cargo run -p lab --bin c14_profiles               # dev
cargo run --release -p lab --bin c14_profiles     # release
```

我在本机的实际输出（节选关键行）：

```text
# dev
步骤 1: cfg!(debug_assertions) = true
步骤 6: 裸 `255u8 + 1` panic 了 (dev：overflow-checks 默认开启)
步骤 7: debug_assert! 里的表达式执行次数 = 1   (dev 为 1，release 为 0)
步骤 8: sum = 3749999925000000, 耗时 = 1.68s

# release
步骤 1: cfg!(debug_assertions) = false
步骤 6: 裸 `255u8 + 1` = 0   (release：overflow-checks 关闭，静默回绕)
步骤 7: debug_assert! 里的表达式执行次数 = 0   (dev 为 1，release 为 0)
步骤 8: sum = 3749999925000000, 耗时 = 30.88ms
```

同一个 5000 万次的循环：dev 1.68 s，release 30.9 ms，差了约 50 倍。这就是为什么「Rust 慢」的抱怨通常来自忘了 `--release`。

> ⚠️ 坑：**永远不要拿 dev 构建做性能测试**。也不要把「release 下溢出回绕」当成可依赖的行为：写代码时想要回绕就明确用 `wrapping_add`，想要饱和用 `saturating_add`，想要检测用 `checked_add`。这三个在任何 profile 下行为都一样。

> ⚠️ 坑：`debug_assert!(cond)` 的 `cond` 在 release 里**根本不执行**，所以别在里面写有副作用的表达式（demo 里的 `hits += 1` 就是故意演示这一点）。

### 覆盖默认值

在 `Cargo.toml` 里只写你想改的项，其余保持默认：

```toml
[profile.dev]
opt-level = 1        # 开发时稍微优化一点，游戏/图像类项目很常见

[profile.release]
opt-level = 3
```

> 🔍 想不起名字时：「调编译优化」「release 体积太大」「panic 改 abort」→ `[profile.release]`、`opt-level = "z"`、`lto`、`strip`、`panic = "abort"`、`codegen-units = 1`。

本仓库根 `Cargo.toml` 就有一段（工作空间里**只有根 Cargo.toml 的 `[profile]` 生效**，成员包里的会被忽略并给警告）：

```toml
[profile.dev]
# 学习用：编译快一点，调试信息保留
opt-level = 0
debug = true
```

### 常用的发布调优组合

```toml
[profile.release]
opt-level = 3        # 默认；体积优先用 "s" 或 "z"
lto = "fat"          # 跨 crate 全局优化；true 等价于 "fat"，"thin" 折中
codegen-units = 1    # 牺牲编译时间换更好优化
panic = "abort"      # panic 直接终止，去掉展开表，体积更小
strip = true         # 去掉符号（等价于 "symbols"）

# 只对依赖库使用不同设置：依赖优化更激进，自己的代码保持好调试
[profile.dev.package."*"]
opt-level = 3

# 只给某个包单独设置
[profile.release.package.some_heavy_dep]
opt-level = 2
```

`[profile.<name>.package."*"]` 匹配**所有非工作空间成员**的依赖（本地成员不受影响）。「dev 下依赖用 `opt-level = 3`」是游戏、图像、数据处理项目的经典技巧：依赖只编译一次，之后增量编译只重编你的代码，运行速度却快很多。

### 自定义 profile：inherits

除了 dev/release，还有 `test`、`bench`（继承自 dev / release）。你也可以自定义，必须用 `inherits` 指明继承自谁。我在沙盒里验证过：

```toml
[profile.release]
opt-level = 3
lto = "fat"
codegen-units = 1
panic = "abort"
strip = true

[profile.profiling]
inherits = "release"   # 其余全部沿用 release
debug = true           # 但保留调试符号，方便 perf / Instruments 采样
strip = false
```

```bash
cargo build --profile profiling   # 产物在 target/profiling/
```

```text
Finished `profiling` profile [optimized + debuginfo] target(s) in 2m 02s
402088 target/profiling/cust      <- 带符号
302432 target/release/cust        <- 已 strip
```

> 🧠 对比：Swift 里 `-Ounchecked` 才会去掉溢出检查，Debug 与 Release 默认都会对 `+` 溢出陷入崩溃（trap）。Rust 的默认是「debug 检查、release 回绕」，行为不同，要小心。Go 的整数永远回绕；C 的有符号溢出是 UB。

> 🛠️ 社区实践：二进制发布常用 `lto = "thin"`/`"fat"` + `codegen-units = 1` + `panic = "abort"` + `strip = true`；性能剖析另建 `profiling` profile 保留符号。更多见 [x05-debugging-and-performance.md](x05-debugging-and-performance.md)。

---

## 14.2 把 crate 发布到 Crates.io

[crates.io](https://crates.io/) 是 Rust 的官方包仓库，类似 npm、PyPI、CocoaPods trunk。你引用的所有 `rand = "0.9"` 都从这里（的索引）来。

### 写出有用的文档注释

**是什么**：以 `///` 开头的注释，Markdown 写成，附着在**它后面**的项（函数、结构体、字段、变体、模块……）上，`cargo doc` 把它渲染成 HTML 网页（就是 docs.rs 上你看到的那种）。

**为什么存在**：文档与代码放一起，不容易过期；而且文档里的代码块可以当测试跑。

```rust
/// 给传入的数字加一。
///
/// # Examples
///
/// ```
/// let arg = 5;
/// let answer = my_crate::add_one(arg);
///
/// assert_eq!(6, answer);
/// ```
pub fn add_one(x: i32) -> i32 {
    x + 1
}
```

（这段在库 crate 里才是完整的；在本文件里为了让 rustdoc 校验，下面用不依赖外部 crate 的写法。）

文档注释的第一段是「摘要」，会显示在模块的条目列表里，要短、要完整。

常用的**约定小节**（Markdown 的 `#` 标题，不是语法强制，但社区通用）：

| 小节 | 什么时候写 |
|---|---|
| `# Examples` | 几乎每个公开项都应该有；会被当测试执行 |
| `# Panics` | 函数在什么情况下会 panic |
| `# Errors` | 返回 `Result` 时，什么情况返回哪种 `Err` |
| `# Safety` | `unsafe fn`：调用者必须保证的前提（强约定，clippy `missing_safety_doc` 检查） |
| `# Arguments`/`# Returns` | 不少项目也写，但不是标准 |

```rust
/// 把两个数相除。
///
/// # Examples
///
/// ```
/// fn divide(a: i32, b: i32) -> Result<i32, String> {
///     if b == 0 { return Err("除数为 0".to_string()); }
///     Ok(a / b)
/// }
/// assert_eq!(divide(7, 2), Ok(3));
/// ```
///
/// # Errors
///
/// 当 `b == 0` 时返回 `Err`。
///
/// # Panics
///
/// 本函数不会 panic。（一般只写会 panic 的情况）
pub fn divide(a: i32, b: i32) -> Result<i32, String> {
    if b == 0 {
        return Err("除数为 0".to_string());
    }
    Ok(a / b)
}

fn main() {
    println!("{:?}", divide(7, 2)); // 输出: Ok(3)
}
```

配套演示 `c14_doc_comments`（含 `# Panics/# Errors/# Safety` 的格式惯例与 intra-doc link）：

```bash
cargo run -p lab --bin c14_doc_comments
cargo doc -p lab --bin c14_doc_comments --document-private-items --open
```

> 💡 小知识：`cargo doc` 默认只为**库**目标和公开项生成文档；bin 目标默认也能生成（会跳过私有项），加 `--document-private-items` 才包含私有项。我实际运行得到：`Generated /tmp/rl-target-BookCh14/doc/c14_doc_comments/index.html`。`--open` 会用浏览器打开。`cargo doc --no-deps` 跳过依赖的文档，速度快很多。

#### 内部文档链接（intra-doc links）

```rust
/// 参见 [`Point::origin`] 和 [`std::collections::HashMap`]。
pub struct Point { pub x: i32, pub y: i32 }

impl Point {
    /// 原点。
    pub fn origin() -> Self { Point { x: 0, y: 0 } }
}
```

写 `[`Name`]`（方括号加反引号）即可，rustdoc 按作用域解析。写错了会警告（真实输出）：

```text
warning: unresolved link to `nope`
  --> src/lib.rs:22:16
   |
22 |     /// 混合，见 [`nope`]。
   |                    ^^^^ no item named `nope` in scope
   = note: `#[warn(rustdoc::broken_intra_doc_links)]` on by default
```

> 🔍 想不起名字时：「文档里怎么链接到别的类型」→ intra-doc links；「文档里隐藏某项」→ `#[doc(hidden)]`；「文档里内联展示再导出的项」→ `#[doc(inline)]`；「强制要求写文档」→ `#![warn(missing_docs)]`。

rustdoc 常用属性一览：

```rust,ignore
#![warn(missing_docs)]                 // crate 级：缺少公开项文档就警告（在 lib.rs 顶部）
#![doc = include_str!("../README.md")] // 把 README 当作 crate 文档（单一来源）

pub struct Public;

#[doc(hidden)]            // 技术上 pub，但不出现在文档里（宏内部用的辅助函数常这样）
pub fn __internal() {}

#[doc(inline)]            // 把 pub use 的项内联展示到当前页，而不是只显示一个“再导出”链接
pub use std::collections::HashMap;

fn main() {}
```

> ⚠️ 坑：`#![doc = include_str!("../README.md")]` 会把 README 里的 ```` ```rust ```` 代码块当文档测试执行。不想执行的在 README 里标 ```` ```ignore ````/```` ```text ````。

### 文档注释作为测试

**是什么**：文档里 ```` ``` ```` 代码块（默认视为 Rust）会被 `cargo test` 编译并执行，`assert!` 失败就算测试失败。

**为什么存在**：保证文档里的示例永远能跑，示例不再过期。

我在 `/tmp` 沙盒里建了一个 `art` 库来验证（可原样重打）：

```bash
mkdir -p /tmp/c14 && cd /tmp/c14
cargo new --lib art
# 把下一节 art 示例代码放进 art/src/lib.rs（其中 mix 有 # Examples）
cd art && cargo test --doc
```

真实输出：

```text
   Doc-tests art

running 1 test
test src/lib.rs - utils::mix (line 26) ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
```

> ⚠️ 坑：**文档测试只对库目标（lib）运行。** 在只有 `src/main.rs` 的包里执行 `cargo test --doc`，我得到（真实）：
>
> ```text
> error: no library targets found in package `bs`
> ```
>
> 所以 `lab` 里的 `c14_doc_comments` 只演示文档注释的写法与渲染，文档测试要看 `/tmp` 沙盒里的 `art` 库。想在二进制项目里测试示例，把逻辑抽到 `src/lib.rs` 里，`main.rs` 只做薄薄一层。

代码块的标注：

| 标注 | 效果 |
|---|---|
| ```` ```rust ```` 或无标注 | 编译并运行 |
| ```` ```no_run ```` | 只编译，不运行（例如会联网、会死循环的） |
| ```` ```ignore ```` | 跳过（尽量少用，会腐烂） |
| ```` ```should_panic ```` | 必须 panic 才算通过 |
| ```` ```compile_fail ```` / ```` ```compile_fail,E0382 ```` | 必须**编译失败**（可指定错误码）才算通过 |
| ```` ```text ```` | 不是代码，纯文本 |
| 行首 `# ` | 隐藏该行（文档里不显示，但参与编译）。本手册为了让你读原始 Markdown 方便，不使用这个技巧 |

> 💡 小知识：文档测试每个代码块是**独立的小 crate**，通过 `use 你的crate名::...` 使用公开 API。所以它是检验「公共 API 好不好用」的最佳场所。若没写 `fn main`，rustdoc 会把整块包进 `fn main() { ... }`。

### 注释所包含的项：`//!`

`///` 写在项**前面**，描述后面的项；`//!` 写在项**里面**，描述包含它的项，最典型是 `lib.rs` 或模块文件顶部：

```rust
//! # Art
//!
//! 一个建模艺术概念的库。

fn main() {}
```

> 💡 小知识：你已经在 `lab/src/bin/*.rs` 顶部见过 `//!`：它描述的是这个 crate（即这个 bin 目标）本身。

### 用 `pub use` 导出方便的公共 API

**是什么**：`pub use` 把某个路径下的项「再导出」（re-export）到另一个位置。

**为什么存在**：你组织代码的结构（便于维护）和使用者希望看到的结构（便于使用）经常不同。官方的 `art` 例子：内部分成 `kinds` 和 `utils` 两个模块，但使用者不想写 `art::kinds::PrimaryColor`、`art::utils::mix`。

没有再导出时，使用者必须这样：

```rust
// 使用者的代码（假设 art 是外部 crate，这里为了可运行写成内联模块）
mod art {
    pub mod kinds {
        #[derive(Debug)]
        pub enum PrimaryColor { Red, Yellow, Blue }
        #[derive(Debug)]
        pub enum SecondaryColor { Orange, Green, Purple }
    }
    pub mod utils {
        use super::kinds::*;
        pub fn mix(_c1: PrimaryColor, _c2: PrimaryColor) -> SecondaryColor {
            SecondaryColor::Orange
        }
    }
}

use art::kinds::PrimaryColor;
use art::utils::mix;

fn main() {
    let red = PrimaryColor::Red;
    let yellow = PrimaryColor::Yellow;
    println!("{:?}", mix(red, yellow)); // 输出: Orange
}
```

库作者在顶层加几行 `pub use`：

```rust,ignore
// art/src/lib.rs
pub use self::kinds::PrimaryColor;
pub use self::kinds::SecondaryColor;
pub use self::utils::mix;

pub mod kinds { /* ... */ }
pub mod utils { /* ... */ }
```

使用者就可以写 `use art::PrimaryColor; use art::mix;`。`cargo doc` 生成的首页也会把这些项列在顶层。配套演示 `c14_reexport`：

```bash
cargo run -p lab --bin c14_reexport
```

```text
== 1. 通过再导出的短路径 ==
步骤 1: Red + Yellow = Some(Orange)
步骤 2: 是橙色吗？true
步骤 3: Red + Red    = None

== 2. 长短路径指向同一个类型 ==
步骤 4: art::kinds::PrimaryColor::Blue == art::PrimaryColor::Blue ? true
步骤 5: Blue + Yellow = Some(Green)
```

再导出的另一个用处：**把 `kinds` 改成私有模块，只暴露 `pub use`**，使用者就无法依赖内部路径，你以后可以随意重构内部结构而不破坏兼容性。试图越过门面时：

```rust,compile_fail,E0603
mod art {
    mod kinds {
        pub enum PrimaryColor { Red }
    }
    pub use self::kinds::PrimaryColor;
}
fn main() {
    let _ = art::kinds::PrimaryColor::Red;
}
```

```text
error[E0603]: module `kinds` is private
 --> e.rs:8:18
  |
8 |     let _ = art::kinds::PrimaryColor::Red;
  |                  ^^^^^ private module
  |
help: consider importing this unit variant instead
  |
8 -     let _ = art::kinds::PrimaryColor::Red;
8 +     let _ = art::PrimaryColor::Red;
```

> 🧠 对比：Swift 的 `@_exported import` 和 ObjC 的 umbrella header 做的是同一件事：把内部多个模块汇总成一个对外门面。

> 🛠️ 社区实践：很多 crate 在 `lib.rs` 写一个 `pub mod prelude { pub use ...; }`，让使用者 `use my_crate::prelude::*;` 一行引入常用项（`std::io::prelude`、`rayon::prelude` 就是这种）。

### 创建 Crates.io 账号

1. 用 **GitHub 账号**登录 [crates.io](https://crates.io/)（目前只支持 GitHub 登录）。
2. 到 [Account Settings → API Tokens](https://crates.io/settings/tokens) 新建一个 token（可限制作用域，如只允许 `publish-new`/`publish-update`；也可设置过期时间）。
3. 本地执行：

```bash
cargo login
# 粘贴 token 后回车
```

token 保存在 `$CARGO_HOME/credentials.toml`（默认 `~/.cargo/credentials.toml`）。**绝不要把 token 提交进仓库**。CI 里用环境变量 `CARGO_REGISTRY_TOKEN`。

没登录就发布，真实报错：

```text
error: no token found, please run `cargo login`
or use environment variable CARGO_REGISTRY_TOKEN
```

> 💡 小知识：第一次发布前，crates.io 要求你在账号上**验证邮箱**。`cargo logout` 清除本地 token。

> 🛠️ 社区实践：新项目推荐 [Trusted Publishing](https://crates.io/docs/trusted-publishing)（GitHub Actions 通过 OIDC 换取短期 token，不用长期存 token）。`[未验证]`：我没有实际配置过，细节以 crates.io 文档为准。

### 给新 crate 添加元数据

`Cargo.toml` 的 `[package]` 里要有这些信息才能发布（`cargo publish` 本身只硬性要求少数几项，但 crates.io 页面和搜索依赖这些）：

```toml
[package]
name = "guessing_game_demo_xyz"   # 全 crates.io 唯一，先到先得
version = "0.1.0"
edition = "2024"
rust-version = "1.85"
description = "A fun game where you guess what number the computer has chosen."
license = "MIT OR Apache-2.0"     # SPDX 表达式
repository = "https://github.com/you/guessing_game"
readme = "README.md"
keywords = ["game", "guess"]      # 最多 5 个
categories = ["games"]            # 必须是 crates.io 预定义的分类
```

逐项说明：

- **`name`**：全局唯一，先到先得。不能与已存在的包同名（大小写、`-` 和 `_` 视为相同）。**不要为了「占坑」注册空壳**，这违反 crates.io 政策，可能被回收。
- **`description`**：一两句话，没有它 `cargo publish` 会失败（crates.io 要求）。
- **`license`**：一个 [SPDX 许可证标识符](https://spdx.org/licenses/)表达式。Rust 生态惯例是 `MIT OR Apache-2.0`（双许可，使用者任选）。`license` 和 `license-file`（指向一个自定义许可证文件）二选一。多个用 `OR`/`AND`/`WITH`。
- **`repository`/`homepage`/`documentation`**：链接。`documentation` 不写时，crates.io 默认指向 docs.rs。
- **`readme`**：显示在 crates.io 页面上。Cargo 默认会找 `README.md`，写了该字段而文件不存在会报错（真实输出）：

```text
error: readme `README.md` does not appear to exist (relative to `/private/tmp/c14/art`).
Please update the readme setting in the manifest at `/private/tmp/c14/art/Cargo.toml`.
```

- **`keywords`**：最多 5 个，每个 ≤ 20 字符，ASCII 字母数字、`_`、`-`、`+`。超过 5 个，crates.io 在上传时拒绝；`cargo publish --dry-run` 本地我跑出来是通过的，所以这一条在本地**不会**帮你拦。`[未验证]`（服务端行为）
- **`categories`**：必须取自 [crates.io/category_slugs](https://crates.io/category_slugs)，最多 5 个。
- **`rust-version`**：最低支持的 Rust 版本（MSRV）。版本不满足时 cargo 直接拒绝编译（真实输出）：

```text
error: rustc 1.97.1 is not supported by the following package:
  art@0.1.0 requires rustc 1.999
```

- **`publish = false`**：防止误发布（本仓库根 `[workspace.package]` 就设了它）。也可以是 `publish = ["my-registry"]` 限制只能发到某些私有仓库。
- **`include`/`exclude`**：控制打进包里的文件。默认会包含包目录里的大部分文件（遵守 `.gitignore`）。示例：

```toml
include = ["src/**/*", "README.md", "LICENSE-*"]
# 或
exclude = ["tests/fixtures/big/*", ".github/*"]
```

用 `cargo package --list` 查看**真正会被打包**的文件（真实输出，`include` 生效后）：

```text
Cargo.lock
Cargo.toml
Cargo.toml.orig
README.md
src/lib.rs
```

注意 Cargo 自己生成了 `Cargo.toml`（规范化版本）并保留原文件为 `Cargo.toml.orig`。

> ⚠️ 坑：包大小有上限（crates.io 约 10 MB 压缩后）。常见的事故是把测试数据、截图、`.DS_Store` 打进去了。发布前**一定**看一眼 `cargo package --list`。

### 发布到 Crates.io

> ⚠️ **发布是永久的！** 一个版本一旦发布就**不能覆盖、不能删除**（只能 yank，见后文）。发布前反复确认。

推荐的发布前检查流程：

```bash
cargo package --list          # 看会打包哪些文件
cargo publish --dry-run       # 做所有检查并在临时目录里编译验证，但不上传
cargo publish                 # 真正上传
```

我对 `art` 沙盒包执行 `cargo publish --dry-run --allow-dirty`（真实输出）：

```text
   Packaged 4 files, 2.0KiB (1.1KiB compressed)
   Verifying art v0.1.0 (/private/tmp/c14/art)
   Compiling art v0.1.0 (/tmp/rl-target-BookCh14/package/art-0.1.0)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 9.31s
   Uploading art v0.1.0 (/private/tmp/c14/art)
warning: aborting upload due to dry run
```

缺元数据时 dry-run 给出的警告：

```text
warning: manifest has no description, license, license-file, documentation, homepage or repository
```

流程里发生了什么：打 `.crate` 压缩包 → 在临时目录**解压并重新编译**一遍（确保包本身自洽，没有依赖本地未打包的文件）→ 上传。

其他常用选项：

| 选项 | 作用 |
|---|---|
| `--dry-run` / `-n` | 只检查不上传 |
| `--allow-dirty` | 允许工作目录有未提交改动（默认不允许，防止发布与 git 不一致的代码） |
| `--no-verify` | 跳过「解压后重新编译」验证 |
| `-p <包名>` | 工作空间里指定发布哪个成员 |
| `--workspace` | 发布整个工作空间的所有成员（按依赖顺序），`--exclude` 排除某些 |
| `--registry <名>` | 发到私有/替代仓库（见后面「registries」） |

> ⚠️ 坑：**路径依赖必须同时带版本才能发布。** `add_one = { path = "../add_one" }` 发布时会被拒绝，必须写成 `add_one = { path = "../add_one", version = "0.1.0" }`：本地开发用 path，发布时用 version。并且被依赖的包必须先发布。

### 发布已有 crate 的新版本

改完代码后：改 `Cargo.toml` 里的 `version`，再 `cargo publish`。版本号遵循 [SemVer](https://semver.org/)：`主版本.次版本.修订号`。

| 变更 | 递增 | 例子 |
|---|---|---|
| 只修 bug，API 不变 | 修订号 `0.1.0 → 0.1.1` | 修复边界值 |
| 向后兼容地加功能 | 次版本 `0.1.1 → 0.2.0`（0.x 阶段）/ `1.2.3 → 1.3.0`（≥1.0） | 新增 `pub fn` |
| 破坏性变更 | 主版本 `1.x → 2.0.0`（0.x 阶段则是次版本） | 删/改公开函数签名 |

**0.x 的特殊规则**：Cargo 把 `0.y.z` 的**次版本**当作破坏性边界。`"0.2.3"` 允许 `0.2.x`，但不允许 `0.3.0`。

**什么算破坏性变更**（节选，完整列表见 [SemVer Compatibility](https://doc.rust-lang.org/cargo/reference/semver.html)）：

- 删除/重命名公开项、改函数签名（参数、返回值类型）
- 给公开枚举**加变体**（除非标了 `#[non_exhaustive]`），因为使用者的 `match` 会不完整
- 给公开结构体**加公开字段**（除非 `#[non_exhaustive]`），因为使用者的字面量构造会缺字段
- 给 trait 加没有默认实现的方法
- 提高 `rust-version` 的实践存在争议：多数项目把它当作次版本变更，但**要在 changelog 里写明**
- 去掉或改变默认 features
- 给类型增加了私有字段导致它不再 `Copy` / 不再自动实现 `Send` 等（auto trait 变化）

非破坏性：加新的公开项、加新的带默认实现的 trait 方法、放宽参数类型（更泛化）。可用 [`cargo-semver-checks`](https://crates.io/crates/cargo-semver-checks) 自动检测。

### 使用 `cargo yank` 从 Crates.io 弃用版本

**是什么**：yank（拉回）= 告诉 cargo「别再把这个版本用于**新的**依赖解析」。

**为什么存在**：发布错了不能删（否则别人的项目突然编译不了），只能阻止新使用。

```bash
cargo yank --version 1.0.1          # 把 1.0.1 标记为被拉回
cargo yank --version 1.0.1 --undo   # 反悔：恢复
```

语义要点：

- **已有的 `Cargo.lock` 里锁定该版本的项目仍然能构建**（不会炸掉别人）。
- **新的解析**（没有锁文件，或 `cargo update`）不会再选择该版本。
- **不会删除代码**。如果你不小心泄漏了密钥或 token：yank 没用，**立即吊销并更换密钥**。
- 没登录时执行（真实输出）：`error: no token found, please run `cargo login``。

> 🔍 想不起名字时：「撤回一个发错的版本」→ `cargo yank`；「crate 所有权转让/加协作者」→ `cargo owner --add github-user` / `cargo owner --list`；「crate 不再维护了」→ 在 README 里声明，并考虑 crates.io 上的 deprecated 标记（`[badges.maintenance]` 已不再被 crates.io 使用）。

> ⚠️ 坑：名字抢注（squatting）。crates.io 不允许为了囤积名字注册空包，但也**不会**帮你保留名字。想用的名字要早点发第一个真实版本。

---
## 14.3 Cargo 工作空间（Workspaces）

**是什么**：工作空间 = 一组共享同一个 `Cargo.lock` 和同一个 `target/` 目录的包（package）。
**为什么存在**：项目变大后你会拆成「一个二进制 + 若干库」。拆开后，各包仍想统一依赖版本、一起编译、一起测试。对应 Xcode：一个 `.xcworkspace` 管理多个 project；本仓库就是工作空间（`lab`、`lab-ext`、`exercises`……）。

### 创建工作空间

下面的沙盒可原样重打：

```bash
mkdir -p /tmp/c14/add && cd /tmp/c14/add
```

根目录只放一个 `Cargo.toml`，**没有 `[package]`**（这叫虚拟清单 virtual manifest）：

```toml
[workspace]
resolver = "3"
members = ["adder"]
```

然后创建 `adder` 二进制包：

```bash
cargo new adder
```

```text
    Creating binary (application) `adder` package
```

> 💡 小知识：在工作空间根执行 `cargo new` 会自动把新包加进 `members`。`resolver = "3"`：edition 2024 的新包默认就是 3；**虚拟工作空间根没有 edition，必须自己写 resolver**，否则 cargo 回退到 `"1"` 并警告（真实输出）：
>
> ```text
> warning: virtual workspace defaulting to `resolver = "1"` despite one or more workspace members being on edition 2024 which implies `resolver = "3"`
> ```

目录结构：

```text
├── Cargo.lock      # 整个工作空间只有一个
├── Cargo.toml
├── adder
│   ├── Cargo.toml
│   └── src/main.rs
└── target          # 整个工作空间共用一个（本沙盒用 CARGO_TARGET_DIR 放到 /tmp/rl-target-BookCh14）
```

**共用一个 `target/`**：成员包之间互相依赖时，不会各编译一遍；依赖库也只编译一次。

### 在工作空间中创建第二个包

```bash
cargo new add_one --lib
```

把 `members` 改成 `["adder", "add_one"]`，在 `add_one/src/lib.rs` 里写：

```rust
pub fn add_one(x: i32) -> i32 {
    x + 1
}

fn main() {
    println!("{}", add_one(10)); // 输出: 11
}
```

让 `adder` 依赖它：`adder/Cargo.toml`：

```toml
[dependencies]
add_one = { path = "../add_one" }
```

`adder/src/main.rs`：

```rust,ignore
fn main() {
    let num = 10;
    println!("Hello, world! {num} plus one is {}!", add_one::add_one(num));
}
```

```bash
cargo build
cargo run -p adder          # -p 指定包；也可以 cd adder && cargo run
```

真实输出：

```text
   Compiling add_one v0.1.0 (/private/tmp/c14/add/add_one)
   Compiling adder v0.1.0 (/private/tmp/c14/add/adder)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 4.37s
     Running `/tmp/rl-target-BookCh14/debug/adder`
Hello, world! 10 plus one is 11!
```

> ⚠️ 坑：**工作空间里的包默认并不互相依赖**，哪怕放在同一个 `members` 里。必须在 `[dependencies]` 里用 `path` 显式声明。

> 💡 小知识：在根目录直接 `cargo run`：如果工作空间里只有一个二进制目标，cargo 会自动选它（我实测运行了 `adder`）；有多个二进制时要用 `-p` 或设置 `default-members`/`default-run`。

### 在工作空间中依赖外部包

只有根目录有 `Cargo.lock`，成员包里没有。所以所有成员用**同一份依赖版本**，不会出现「adder 用 rand 0.8，add_one 用 rand 0.9」之类的不兼容。

在 `add_one/Cargo.toml` 中加入：

```toml
[dependencies]
rand = "0.9"
```

`cargo build` 后只在根目录有 `Cargo.lock`。注意：**加在 `add_one` 里的依赖，`adder` 不能直接 `use rand`**，必须在 `adder/Cargo.toml` 里自己也写一遍（可以写相同的版本，因为解析结果由 `Cargo.lock` 统一）。

查看依赖树（真实输出）：

```text
$ cargo tree
add_one v0.1.0 (/private/tmp/c14/add/add_one)
└── rand v0.9.5
    ├── rand_chacha v0.9.0
    │   ├── ppv-lite86 v0.2.21
    │   │   └── zerocopy v0.8.63
    │   └── rand_core v0.9.5
    │       └── getrandom v0.3.4
    │           ├── cfg-if v1.0.5
    │           └── libc v0.2.191
    └── rand_core v0.9.5 (*)
```

（输出按包名排序，`add_one` 排在 `adder` 前面；我只截取了前 10 行。）

#### 现代做法：`[workspace.dependencies]`、`[workspace.package]`、`[workspace.lints]`

官方书没讲，但真实项目全在用。把版本和公共元数据集中在根 `Cargo.toml`，成员用 `.workspace = true` 继承：

```toml
# 根 Cargo.toml
[workspace]
resolver = "3"
members = ["adder", "add_one"]
default-members = ["adder"]      # 在根目录不带 -p 时默认操作哪些包

[workspace.package]              # 公共元数据：成员用 xxx.workspace = true 继承
version = "0.2.0"
edition = "2024"
license = "MIT OR Apache-2.0"
rust-version = "1.85"

[workspace.dependencies]         # 公共依赖版本
rand = { version = "0.9", default-features = false, features = ["std"] }
add_one = { path = "add_one" }

[workspace.lints.rust]
unsafe_code = "forbid"
[workspace.lints.clippy]
pedantic = { level = "warn", priority = -1 }
needless_pass_by_value = "allow"
```

```toml
# adder/Cargo.toml
[package]
name = "adder"
version.workspace = true
edition.workspace = true
license.workspace = true
rust-version.workspace = true

[dependencies]
add_one.workspace = true         # 继承；还可以追加：rand = { workspace = true, features = ["small_rng"] }

[lints]
workspace = true                 # 继承根里的 [workspace.lints]
```

我在沙盒里验证：`cargo metadata` 显示两个包都继承到了版本和许可证：

```text
adder 0.2.0 MIT OR Apache-2.0
add_one 0.2.0 MIT OR Apache-2.0
```

`cargo tree -e features` 显示 `rand feature "std"`（继承的 features 生效），并且 pedantic 的 clippy 对 `add_one` 给出了真实的警告：`this function could have a #[must_use] attribute`（说明 lints 继承确实起作用了）。

> ⚠️ 坑：成员包继承 lints 必须写 `[lints] workspace = true`；光在根里写 `[workspace.lints]` 不会自动生效。

> 🛠️ 社区实践：几乎所有多包项目都用 `[workspace.dependencies]` 统一版本，升级一个依赖只改一处。

### 向工作空间中添加测试

`add_one/src/lib.rs` 里写单元测试（见 [ch11-testing.md](ch11-testing.md)）：

```rust
pub fn add_one(x: i32) -> i32 {
    x + 1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        assert_eq!(3, add_one(2));
    }
}

fn main() {}
```

```bash
cargo test                 # 在根目录：测试 default-members（或全部，视配置）
cargo test --workspace     # 所有成员
cargo test -p add_one      # 只测一个包
```

真实输出（`cargo test -p add_one`，节选）：

```text
test tests::it_works ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

后面那个 `0 passed` 是 `add_one` 的 Doc-tests 运行结果（没有文档测试）。

### 发布工作空间里的包

工作空间**没有「整体发布」**的概念：每个包独立发布到 crates.io，各自有自己的版本。

```bash
cargo publish -p add_one      # 先发被依赖的
cargo publish -p adder
cargo publish --workspace     # 按依赖顺序一次发布全部（较新的 cargo 才有，本机 1.97.1 的 `--help` 里能看到；`--exclude` 可排除）
```

> ⚠️ 坑：成员之间的 path 依赖要同时带 `version`（见 14.2）。用 `[workspace.dependencies]` 写 `add_one = { path = "add_one", version = "0.2.0" }` 一次到位。

> 🧠 对比：SPM 里一个 `Package.swift` 多个 target；Cargo 里是「一个工作空间多个 package，每个 package 再有多个 target（lib/bin/example/test）」。Go 的 `go.work`、npm 的 workspaces、Gradle 的 multi-project 是同一类东西。

---

## 14.4 使用 `cargo install` 安装二进制文件

**是什么**：从 crates.io（或 git、本地路径）下载源码，**在你机器上用 release 模式编译**，把可执行文件放进 `~/.cargo/bin`。
**为什么存在**：Rust 工具（ripgrep、fd、bat、cargo-xxx）用 Rust 写成、以 crate 形式分发，不需要 Homebrew 之类的包管理器也能装。

```bash
cargo install ripgrep       # 注意：crate 名叫 ripgrep，安装出来的可执行文件叫 rg
rg --version
```

`[未验证]`（需要联网下载并编译较久）。装完后可执行文件在 `$HOME/.cargo/bin/rg`。这个目录要在 `PATH` 里（rustup 安装时会写入，用 Homebrew 装的 Rust 需要自己加：`export PATH="$HOME/.cargo/bin:$PATH"`）。

> ⚠️ 坑：**`cargo install` 只能装带二进制目标（`src/main.rs` 或 `[[bin]]`）的包**。库 crate 装不了，那是写进 `Cargo.toml` 当依赖用的。

### 常用选项

| 选项 | 作用 |
|---|---|
| `cargo install <crate>` | 从 crates.io 装最新版 |
| `cargo install <crate> --version 1.2.3` | 指定版本 |
| `--locked` | 使用该 crate 发布时的 `Cargo.lock`（**强烈推荐**，否则依赖会解析到最新版，可能编译失败） |
| `--force` / `-f` | 覆盖已安装的同名程序、强制重装（常用于升级到最新版） |
| `--path <目录>` | 从本地目录安装（开发自己的工具时，反复用它） |
| `--git <URL>` | 从 git 仓库安装，可配 `--branch/--tag/--rev` |
| `--root <目录>` | 安装到别的位置（默认 `$CARGO_HOME`，即 `~/.cargo`） |
| `--bin <名>` / `--bins` | 包里有多个二进制时选择 |
| `--features` | 开启 features |
| `--debug` | 用 dev profile 编译（默认 release） |
| `--list` | 列出已安装的 |
| `--no-track` | 不记录到安装列表 |

我在沙盒里用本地路径安装 `adder`，并安装到临时目录（真实输出，因此不污染 `~/.cargo/bin`）：

```bash
cargo install --path adder --root /tmp/c14/inst
```

```text
    Finished `release` profile [optimized] target(s) in 3.47s
  Installing /tmp/c14/inst/bin/adder
   Installed package `adder v0.2.0 (/private/tmp/c14/add/adder)` (executable `adder`)
warning: be sure to add `/tmp/c14/inst/bin` to your PATH to be able to run the installed binaries
```

```bash
cargo install --list --root /tmp/c14/inst
/tmp/c14/inst/bin/adder
cargo uninstall adder --root /tmp/c14/inst
```

```text
adder v0.2.0 (/private/tmp/c14/add/adder):
    adder
Hello, world! 10 plus one is 11!
    Removing /tmp/c14/inst/bin/adder
```

从 git 安装（我用本地 `file://` 仓库验证了语法，网络上的 GitHub 地址同理）：

```bash
cargo install --git file:///tmp/c14/ed --root /tmp/c14/inst2
```

```text
   Installed package `ed v0.1.0 (file:///tmp/c14/ed#4c47f086)` (executable `ed`)
```

升级：`cargo install <crate> --force --locked`。（`cargo install-update` 来自 `cargo-update` 插件，可一键升级所有已装工具。）

> 🛠️ 社区实践：装工具太慢（每个都本地编译）？用 [`cargo-binstall`](https://github.com/cargo-bins/cargo-binstall) 直接下载预编译二进制：`cargo binstall ripgrep`。常用「cargo 插件」清单：`cargo-edit`（旧时代的 `cargo add`，现已并入 cargo）、`cargo-watch`（文件变化自动重跑）、`cargo-expand`（展开宏）、`cargo-audit`（漏洞扫描）、`cargo-deny`（许可证/来源/重复依赖策略）、`cargo-nextest`（更快的测试运行器）、`cargo-machete`（找未使用依赖）、`cargo-outdated`（找过期依赖）、`cargo-release`（发布流程自动化）。详细见 [x04-toolchain-and-workflow.md](x04-toolchain-and-workflow.md)。

> 🧠 对比：`cargo install` ≈ `go install`、`npm i -g`、`pip install --user`、`brew install`（但是从源码编译）。

> 🔍 想不起名字时：「装一个 Rust 写的命令行工具」→ `cargo install`；「它装到哪了」→ `~/.cargo/bin`；「卸载」→ `cargo uninstall`；「装了哪些」→ `cargo install --list`。

---

## 14.5 使用自定义命令扩展 Cargo

**是什么**：只要 `PATH` 里有一个叫 `cargo-something` 的可执行文件，就能用 `cargo something` 运行它。
**为什么存在**：让社区无需改 Cargo 本身就能扩展命令，`cargo add`（原 `cargo-edit` 的一部分）、`cargo clippy`、`cargo fmt` 都是这样来的。

沙盒验证（可原样重打）：

```bash
mkdir -p /tmp/c14/bin
printf '#!/bin/sh\necho "hello from cargo-hello, args: $@"\n' > /tmp/c14/bin/cargo-hello
chmod +x /tmp/c14/bin/cargo-hello

export PATH="/tmp/c14/bin:$PATH"
cargo hello a b
cargo --list | grep -n hello
```

真实输出：

```text
hello from cargo-hello, args: hello a b
18:    hello
```

注意两个细节：

1. `cargo --list` 会列出 PATH 上所有 `cargo-*` 可执行文件（上面输出里的 `hello`）。
2. **脚本收到的第一个参数是子命令名本身**（`hello`），后面才是用户参数 `a b`。`cargo help hello` 会转调成 `cargo-hello hello --help`（真实输出 `args: hello --help`），所以自己的子命令需要处理 `--help`。

> 💡 小知识：Rust 写的子命令通常用 `clap` 解析参数。cargo 还会设置环境变量 `CARGO` 指向它自己的路径，子命令里想再调用 cargo 应该用它（`std::env::var("CARGO")`），而不是硬编码 `cargo`。也可以用 `cargo metadata --format-version 1` 获取项目信息，这是各种插件读取项目的标准办法。

> 🛠️ 社区实践：想发布一个自己的子命令，就做一个叫 `cargo-xxx` 的 crate 并 `cargo publish`，用户 `cargo install cargo-xxx` 即可使用。

> 🔍 想不起名字时：`cargo --list`（列出所有命令，包括插件）、`cargo help <子命令>`、`cargo <子命令> --help`、`cargo alias`（见后文 `[alias]`）。

---
## 14.6（扩展）Cargo 命令速查

官方书到此为止，下面是日常真正会用到的部分。先看全貌：`cargo --list`（本机 1.97.1 的真实列表包含 add、bench、build、check、clean、clippy、config、doc、fetch、fix、fmt、generate-lockfile、help、info、init、install、locate-project、login、logout、metadata、new、owner、package、pkgid、publish、remove、report、run、rustc、rustdoc、search、test、tree、uninstall、update、vendor、version、yank，外加 PATH 上的 `cargo-*` 插件）。

| 命令 | 做什么 | 常用写法 |
|---|---|---|
| `cargo new` / `init` | 新建包 / 在现有目录初始化 | `cargo new foo`、`--lib`、`--vcs none`、`--edition 2024`、`--name x` |
| `cargo add` / `remove` | 增删依赖（改 Cargo.toml） | `cargo add serde --features derive`、`--dev`、`--build`、`--optional`、`--no-default-features`、`cargo remove cc --build` |
| `cargo update` | 更新 `Cargo.lock` | `cargo update`、`cargo update -p serde`、`--precise 1.0.100` |
| `cargo tree` | 依赖树 | `-d`（重复版本）、`-i rand_core`（谁依赖了它）、`-e features`（看 features）、`-p 包名`、`--prune` |
| `cargo check` | 只做类型检查，不生成可执行代码（最快） | `cargo check --all-targets` |
| `cargo build` | 编译 | `--release`、`--profile x`、`-p`、`--features a,b`、`--all-features`、`--target x86_64-…` |
| `cargo run` | 编译并运行 | `cargo run --bin x`、`--example x`、`-- 程序参数` |
| `cargo test` | 单元/集成/文档测试 | `cargo test 名字过滤`、`--doc`、`--lib`、`-- --nocapture`、`--workspace` |
| `cargo bench` | 基准测试 | 稳定版只能跑 `#[bench]` 以外的自定义 harness（如 criterion） |
| `cargo doc` | 生成文档 | `--open`、`--no-deps`、`--document-private-items` |
| `cargo fmt` | 格式化（rustfmt） | `cargo fmt --check` 用于 CI |
| `cargo clippy` | lint | `cargo clippy -- -D warnings`、`--fix` |
| `cargo fix` | 自动应用编译器建议 | `cargo fix --edition`（升级 edition 时用，见 [x07](x07-editions-and-new-features.md)） |
| `cargo clean` | 删除 `target/` | `-p 包名`、`--release` |
| `cargo install` / `uninstall` | 装/卸二进制 | 见 14.4 |
| `cargo package` | 打包为 `.crate` | `--list` |
| `cargo publish` | 发布 | `--dry-run` |
| `cargo yank` | 拉回版本 | `--version x.y.z`、`--undo` |
| `cargo login` / `logout` | 保存/清除 token | |
| `cargo owner` | 管理 crate 所有者 | `--add`、`--remove`、`--list` |
| `cargo search` | 搜索 crates.io | `cargo search serde --limit 5`（需联网，`[未验证]`）；更常用 [crates.io](https://crates.io)/lib.rs 网页，或 `cargo info` |
| `cargo info` | 显示某个包的信息 | `cargo info rand`（真实输出：版本、license、rust-version、features 列表等） |
| `cargo metadata` | 机器可读的项目元数据（JSON） | `cargo metadata --no-deps --format-version 1 \| jq` |
| `cargo vendor` | 把依赖源码复制进本地目录（离线构建） | `cargo vendor vendor/` |
| `cargo fetch` | 只下载依赖 | 为之后 `--offline` 做准备 |
| `cargo generate-lockfile` | 重新生成 `Cargo.lock` | |
| `cargo locate-project` | 打印 Cargo.toml 位置 | `--workspace`：真实输出 `{"root":"/private/tmp/c14/add/Cargo.toml"}` |
| `cargo pkgid` | 打印包的完整标识符 | |
| `cargo report` | 报告类，例如 future-incompat | `cargo report future-incompatibilities` |
| `cargo rustc` / `cargo rustdoc` | 给 rustc/rustdoc 额外参数 | `cargo rustc -- --emit asm` |

> 🔍 想不起名字时：「看看哪个包重复引入了两个版本」→ `cargo tree -d`；「为什么这个包被引入了」→ `cargo tree -i 包名`；「某个依赖开了哪些 features」→ `cargo tree -e features -i 包名`。

> ⚠️ 坑：`--explain E0382` 是 **rustc** 的参数（`rustc --explain E0382`），不是 cargo 的；cargo 没有这个命令。

> 🧠 对比：`cargo check` ≈ Xcode 里只做「Analyze/类型检查」不链接；`cargo clean` ≈ Product → Clean Build Folder。

---

## 14.7（扩展）Cargo.toml 全解剖

### `[package]` 字段

```toml
[package]
name = "my-crate"            # 包名；crate 名 = 包名里的 - 换成 _（代码里 my_crate::）
version = "0.3.1"
edition = "2024"
rust-version = "1.85"        # MSRV
description = "..."
license = "MIT OR Apache-2.0"
license-file = "LICENSE"     # 与 license 二选一
repository = "https://github.com/you/my-crate"
homepage = "https://..."
documentation = "https://docs.rs/my-crate"
readme = "README.md"
keywords = ["a", "b"]        # ≤ 5
categories = ["command-line-utilities"]
authors = ["You <you@example.com>"]   # 已不再必需，新项目一般省略
include = ["src/**", "README.md"]     # 或 exclude = [...]
default-run = "my-cli"       # 多个 bin 时 `cargo run` 默认运行哪个
publish = false              # 禁止发布
build = "build.rs"           # build 脚本；设为 false 禁用自动发现
links = "foo"                # 声明链接了某个原生库（-sys crate 用）
autobins = true              # 自动发现 src/bin/*.rs；本仓库 lab 就靠它
resolver = "3"               # 单包时通常不用写；edition 2024 隐含
```

> 💡 小知识：包名 `my-crate` 与代码里用的 crate 名 `my_crate`：连字符会被换成下划线。

### 依赖版本要求

```toml
[dependencies]
a = "1.2.3"        # 等价于 ^1.2.3  → >=1.2.3, <2.0.0
b = "^1.2"         # >=1.2.0, <2.0.0
c = "~1.2.3"       # >=1.2.3, <1.3.0（只允许修订号变）
d = "1.*"          # 通配（crates.io 拒绝纯 "*"）
e = "=1.2.3"       # 精确锁定
f = ">=1.2, <1.5"  # 比较与组合
g = "0.3"          # 0.x：>=0.3.0, <0.4.0（0.x 的次版本是破坏边界）
```

> ⚠️ 坑：**默认写 `"1.2.3"` 就是 `^`**，会自动接受 1.x 的更新（只要 `cargo update` 或没有锁文件）。真正「钉死版本」要写 `=1.2.3`，但库不应该这样做（会让使用者的依赖解析冲突）。

> ⚠️ 坑：crates.io 拒绝用纯 `*` 作为依赖版本（Cargo FAQ：自 2016-01-22 起对所有包生效）。

### 依赖的其他写法

```toml
[dependencies]
# features 与默认 features
serde = { version = "1", features = ["derive"] }
tokio = { version = "1", default-features = false, features = ["rt", "macros"] }

# 可选依赖：只有开启对应 feature 才编译
regex = { version = "1", optional = true }

# 重命名：同一个库两个大版本共存，或简化名字
rand08 = { package = "rand", version = "0.8" }
rand09 = { package = "rand", version = "0.9" }

# 路径依赖 / git 依赖
local = { path = "../local" }                         # 发布时要再加 version
gitdep = { git = "https://github.com/x/y", branch = "main" }
gitdep2 = { git = "https://github.com/x/y", tag = "v1.0" }
gitdep3 = { git = "https://github.com/x/y", rev = "a1b2c3d" }

# 其他仓库（registry）
internal = { version = "1", registry = "my-registry" }

[dev-dependencies]         # 仅 test/example/bench 用，不会传递给使用者
proptest = "1"

[build-dependencies]       # 仅 build.rs 用
cc = "1"

# 平台相关依赖
[target.'cfg(windows)'.dependencies]
winapi = "0.3"
[target.'cfg(target_os = "macos")'.dependencies]
core-foundation = "0.10"
[target.x86_64-unknown-linux-gnu.dependencies]
openssl = "0.10"
```

我在沙盒里用 `cargo add` 验证了命令对 Cargo.toml 的效果：

```bash
cargo add serde --features derive --optional
cargo add --dev pretty_assertions
cargo add --build cc && cargo remove cc --build
```

产出（节选）：

```toml
[dependencies]
serde = { version = "1.0.229", features = ["derive"], optional = true }

[features]
serde = ["dep:serde"]          # cargo add --optional 自动补上了这一行

[dev-dependencies]
pretty_assertions = "1.4.1"
```

### 覆盖依赖：`[patch]` 与已弃用的 `[replace]`

想临时用本地修改版的依赖（比如你给上游修了 bug、PR 还没合并）：

```toml
[patch.crates-io]
rand = { path = "../myrand" }              # 或 git = "...", branch = "fix"
```

我在 `/tmp` 沙盒里做了验证：`app` 依赖 `rand = "0.9"`，把 `[patch.crates-io]` 指向本地版本号 `0.9.99` 的假 `rand`，`cargo tree` 显示：

```text
app v0.1.0 (/private/tmp/c14/pt/app)
└── rand v0.9.99 (/private/tmp/c14/pt/myrand)
```

`[patch]` 只在**工作空间根**的 Cargo.toml 里生效，整个依赖图里所有对 crates.io 上 `rand` 的引用都会被替换。`[replace]` 是旧机制，已被 `[patch]` 取代并弃用，新项目不要用。

### `[features]`：条件编译开关

feature 是**可加的（additive）布尔开关**，用于可选功能或可选依赖。

```toml
[features]
default = ["std"]                     # 默认开启的 features
std = []                              # 普通 feature（空列表）
fancy = ["std"]                       # 开启 fancy 会同时开启 std
json = ["dep:serde_json"]             # dep: 语法：隐式 feature 名不再自动出现
net = ["tokio/net"]                   # 开启依赖 tokio 的 net feature
tls = ["reqwest?/native-tls"]         # "?/" 弱依赖：只有 reqwest 本来就被启用时才附带它的 native-tls
all = ["std", "json", "net"]
```

- **`dep:` 语法**（Rust 1.60+）：带 `optional = true` 的依赖默认会隐式产生同名 feature。写了 `dep:xxx` 后，隐式 feature 消失，你可以给 feature 起个更友好的名字，且不暴露依赖名。
- **`pkg?/feat`（弱依赖 features）**：对可选依赖，只在它**已经被别的路径启用**时才开启其 feature，不会反过来把可选依赖也拉进来。

在代码里：

```rust
#[cfg(feature = "json")]
pub fn to_json() { /* ... */ }

fn main() {
    if cfg!(feature = "std") {
        println!("std on");
    }
}
```

配套演示 `c14_features`，在 `lab/Cargo.toml` 里声明了（加了 `c14-` 前缀避免与其他章节撞名）：

```toml
[features]
default = []
c14-verbose = []
c14-fancy = []
c14-all = ["c14-verbose", "c14-fancy"]   # 蕴含两个
```

```bash
cargo run -p lab --bin c14_features
cargo run -p lab --bin c14_features --features c14-verbose
cargo run -p lab --bin c14_features --features c14-all
```

真实输出（无 feature / c14-all 的关键行）：

```text
步骤 1: c14-verbose = false
步骤 3: -- hello features --

步骤 1: c14-verbose = true
  [verbose] 准备打印横幅
步骤 3: ★★★ hello features ★★★
  [verbose] 横幅打印完毕
```

> ⚠️ 坑：**features 是可加的（additive），并且在整个依赖图里「合并」（统一，unification）。** 如果 A 依赖 `serde`（无 derive），B 依赖 `serde` 并开启 `derive`，那么**同时构建 A 和 B 时，serde 编译一份，且开启 `derive`**。所以 feature 绝不能是「互斥」的，也不要设计成「开启它会移除某功能」；否则会因为别的 crate 开启而悄悄改变你的行为。

我在沙盒里验证了（`a` 无 features、`b` 开 `derive`、`app` 依赖二者）：整个工作空间视图里 serde 的 `derive` feature 来自 `b`：

```text
$ cargo tree -e features -i serde
serde v1.0.229
└── a v0.1.0 (/private/tmp/c14/uni/a)
    └── a feature "default" (command-line)
        └── app v0.1.0 (/private/tmp/c14/uni/app)
            └── app feature "default" (command-line)
├── serde feature "default"
│   └── b v0.1.0 (/private/tmp/c14/uni/b)
├── serde feature "derive"
│   └── b v0.1.0 (/private/tmp/c14/uni/b) (*)
├── serde feature "serde_derive"
│   └── serde feature "derive" (*)
└── serde feature "std"
    └── serde feature "default" (*)
```

而只看 `a` 时（`cargo tree -p a -e features -i serde`）只剩 `a` 一条路径，没有 `derive`。resolver 2/3 的规则：**构建依赖、开发依赖、不同 target 的平台依赖的 features 不再与正常依赖统一**；resolver 1 则全部统一（`proc-macro` 与主程序混用同一 feature 时的老 bug 来源）。resolver 3（edition 2024 默认）在 resolver 2 的基础上让依赖解析**感知 `rust-version`**（`resolver.incompatible-rust-versions = "fallback"`）：选版本时优先选与你 MSRV 兼容的。证据：我的沙盒里 `Locking 7 packages to latest Rust 1.97.1 compatible versions`。

> 🧠 对比：Swift 里是 `#if canImport(X)` / 编译条件 `-D FLAG`（SPM 的 `.define("X", .when(...))`）；C/C++ 是 `#ifdef`。Cargo features 把「条件编译标志 + 可选依赖」合在了一起。

> 🛠️ 社区实践：`default = ["std"]` + `no_std` 支持是库的常见写法；避免给「大功能」设太多 feature，每多一个就多一倍测试组合（用 `cargo hack --feature-powerset` 测试全部组合）。

### 目标（target）段：`[lib]`、`[[bin]]`、`[[example]]`、`[[test]]`、`[[bench]]`

```toml
[lib]
name = "my_crate"
path = "src/lib.rs"
crate-type = ["lib"]              # 也可以 "cdylib"（给 C/Swift 调用）、"staticlib"、"proc-macro"
doctest = true

[[bin]]                           # 双括号 = 数组，可有多个
name = "my-cli"
path = "src/cli.rs"
required-features = ["cli"]       # 没开这个 feature 就不编译这个 bin

[[example]]
name = "demo"
path = "examples/demo.rs"         # 默认就会自动发现 examples/*.rs，运行：cargo run --example demo

[[test]]
name = "integration"
path = "tests/integration.rs"
harness = false                   # 关闭内置测试框架，自己写 main

[[bench]]
name = "perf"
harness = false                   # 配合 criterion 必须关
```

自动发现规则：`src/main.rs`（主 bin）、`src/bin/*.rs` 和 `src/bin/*/main.rs`（更多 bin）、`examples/`、`tests/`、`benches/`。本仓库 `lab` 正是靠 `src/bin/` 自动发现，所以不需要写任何 `[[bin]]`。

> 🧠 对比：iOS 里一个 Xcode project 有多个 target（App、Extension、Tests）；Cargo 是一个 package 下的多个 target。把可复用逻辑放 `lib`，`main` 只做入口，是 Rust 的标准结构，这样 `cargo test --doc` 与集成测试才能工作。

### `[lints]`：lint 配置进 Cargo.toml

```toml
[lints.rust]
unsafe_code = "forbid"
unexpected_cfgs = { level = "warn", check-cfg = ['cfg(my_flag)'] }

[lints.clippy]
pedantic = { level = "warn", priority = -1 }   # 先整体设 warn，priority 小的先应用
unwrap_used = "deny"
needless_pass_by_value = "allow"               # 个别项覆盖整体设置
```

- 级别：`"forbid"`、`"deny"`、`"warn"`、`"allow"`。
- `priority`：数值越小越先应用；用来让「组」先生效、「单项」覆盖它。**组里设了 priority = -1 才能被后面的单项覆盖**。
- 在工作空间中：根写 `[workspace.lints.*]`，成员写 `[lints] workspace = true`（见 14.3，我验证过）。

> 🛠️ 社区实践：用 `[lints]` 取代过去散落在每个文件顶部的 `#![deny(...)]`、`#![warn(clippy::pedantic)]`。

### `[profile.*]`

见 14.1。要点：`opt-level`、`lto`、`codegen-units`、`panic`、`strip`、`debug`、`incremental`、`overflow-checks`、`[profile.release.package."*"]`、自定义 profile 用 `inherits`。

### `[workspace]`

见 14.3：`members`、`exclude`、`default-members`、`resolver`、`[workspace.dependencies]`、`[workspace.package]`、`[workspace.lints]`。

`exclude = ["experiments"]` 让目录即使位于工作空间下也不属于它；用于工作空间里放着一个独立 crate。

---

## 14.8（扩展）Cargo.lock：要不要提交？

`Cargo.lock` 记录了**一次成功构建时每个依赖的确切版本**，保证不同机器/不同时间构建结果一致。

**当前（Cargo 官方 FAQ）的说法**（原文，我已读取核对）：

> While `cargo new` defaults to tracking `Cargo.lock` in version control, whether you do is dependent on the needs of your package.

也就是说：`cargo new` 现在**默认不再把 `Cargo.lock` 放进 `.gitignore`**（无论库还是二进制）；FAQ 列出提交锁文件的好处：`git bisect`、让 CI 只因新提交而失败、减少贡献者之间的差异、验证 MSRV 等。同时它也提醒：**`Cargo.lock` 不影响使用你库的人**（使用者只看 `Cargo.toml`），而且锁文件可能产生合并冲突。

> ⚠️ 坑：很多旧文章还写着「库不要提交 `Cargo.lock`，应用才提交」，那是旧指南，已被替换。结论：**二进制必须提交；库也建议提交**，同时在 CI 里额外跑一遍 `cargo update` 后的构建，验证「最新依赖」也能编译。
>
> 对应地，`cargo install` 默认**忽略**发布包里的 `Cargo.lock`（用最新兼容依赖），所以发二进制工具时让用户 `cargo install --locked`。

---

## 14.9（扩展）cfg：条件编译

```rust
#[cfg(target_os = "macos")]
fn platform() -> &'static str { "macOS" }

#[cfg(not(target_os = "macos"))]
fn platform() -> &'static str { "other" }

// 条件属性：满足条件才附加后面的属性
#[cfg_attr(debug_assertions, derive(Debug))]
struct Probe(u8);

fn main() {
    println!("{}", platform());
    // cfg!() 是表达式（运行期是 bool 常量），所有分支都参与类型检查
    if cfg!(debug_assertions) {
        println!("debug build");
    }
    let _ = Probe(1);
}
```

常用条件：`target_os`、`target_arch`、`target_pointer_width`、`target_endian`、`unix`/`windows`、`debug_assertions`、`test`、`feature = "x"`、`all(..)`/`any(..)`/`not(..)`。

| | `#[cfg(...)]` | `cfg!(...)` |
|---|---|---|
| 种类 | 属性：不满足就**整个删掉**该项 | 宏：展开为 `true`/`false` |
| 未选分支要通过类型检查？ | 不要（可引用平台独有 API） | 要（两个分支都得编译通过） |

配套演示 `c14_cfg_and_env` 的真实输出（macOS arm64）：

```text
步骤 1: target_os          = macos
步骤 2: target_arch        = aarch64
步骤 3: 指针宽度           = 64 位指针
步骤 4: 平台家族           = unix 家族（含 macOS/Linux）
步骤 7: CARGO_PKG_NAME    = lab
步骤 10: CARGO_BIN_NAME   = c14_cfg_and_env
步骤 11: option_env!("C14_COMPILE") = None
步骤 12: 运行期 C14_DEMO 读取失败：environment variable not found（...）
```

加上 `C14_DEMO=hello C14_COMPILE=x`：

```text
步骤 11: option_env!("C14_COMPILE") = Some("x")
步骤 12: 运行期 C14_DEMO = "hello"
```

> 🧠 对比：Swift 的 `#if os(macOS)`、`#if DEBUG`；ObjC/C 的 `#if TARGET_OS_IOS`、`#ifdef DEBUG`。区别：Rust 的 `#[cfg]` 作用在语法项上，不是文本预处理，所以不会出现「预处理后语法坏掉」。

写拼错的 feature 名时，新 rustc 的 `unexpected_cfgs` 会警告（给出你该在 `Cargo.toml` 的 `[features]` 声明）。

### 环境变量一览

| 变量 | 何时 | 用途 |
|---|---|---|
| `env!("CARGO_PKG_NAME")` / `CARGO_PKG_VERSION` / `CARGO_PKG_AUTHORS` / `CARGO_MANIFEST_DIR` / `CARGO_BIN_NAME` | **编译期**，cargo 注入 | 在代码里嵌入版本号、定位资源文件 |
| `env!("X")` | 编译期，缺失则**编译失败** | |
| `option_env!("X")` | 编译期，返回 `Option<&'static str>` | |
| `std::env::var("X")` | **运行期** | |
| `CARGO_TARGET_DIR` | cargo 读取 | 改 `target/` 位置（本章验证全程使用它） |
| `RUSTFLAGS` | cargo 读取 | 传给 rustc 的额外参数，如 `RUSTFLAGS="-C target-cpu=native"` |
| `CARGO_HOME` | cargo 读取 | cargo 的家目录（默认 `~/.cargo`：registry 缓存、`bin`、`credentials.toml`） |
| `CARGO_REGISTRY_TOKEN` | cargo 读取 | CI 里发布用 |
| `RUST_BACKTRACE=1`/`full` | **运行期，被 Rust 运行时读取** | panic 时打印回溯 |
| `CARGO_PKG_*` 等 | build.rs | 见下节 |

缺失的 `env!` 的真实报错：

```text
error: environment variable `NO_SUCH_VAR_XYZ` not defined at compile time
  = help: use `std::env::var("NO_SUCH_VAR_XYZ")` to read the variable at run time
```

---

## 14.10（扩展）`build.rs` 入门

**是什么**：在包根放一个 `build.rs`，Cargo 会先编译并运行它，再编译包本身。
**为什么存在**：生成代码、编译 C 库（`cc` crate）、探测系统库、设置条件编译标志。

> ⚠️ 本仓库的 `lab` **没有** `build.rs`（它会影响 lab 下全部 bin），下面是 `/tmp/c14/bs` 沙盒里验证的：

`build.rs`：

```rust,ignore
use std::{env, fs, path::Path};
fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rerun-if-changed=templates/");        // 只有这些文件变了才重跑
    println!("cargo::rustc-env=BUILD_GREETING=hi from build.rs");
    println!("cargo::rustc-check-cfg=cfg(has_gen)");       // 声明自定义 cfg，避免 unexpected_cfgs 警告
    println!("cargo::rustc-cfg=has_gen");                  // 启用自定义 cfg
    println!("cargo::warning=this is a build.rs warning");
    let out = env::var("OUT_DIR").unwrap();                // 生成物应写到 OUT_DIR
    fs::write(Path::new(&out).join("gen.rs"), "pub const ANSWER: u32 = 42;\n").unwrap();
}
```

`src/main.rs`：

```rust,ignore
include!(concat!(env!("OUT_DIR"), "/gen.rs"));
fn main() {
    println!("{} {}", env!("BUILD_GREETING"), ANSWER);
    println!("has_gen={}", cfg!(has_gen));
    println!("{} {}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
}
```

真实输出：

```text
   Compiling bs v0.1.0 (/private/tmp/c14/bs)
warning: bs@0.1.0: this is a build.rs warning
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.73s
     Running `/tmp/rl-target-BookCh14/debug/bs`
hi from build.rs 42
has_gen=true
bs 0.1.0
```

第二次 `cargo run` 不再重编译，也不再打印警告（输入没变）。

> 💡 小知识：**新语法 `cargo::` （双冒号）** 自 Rust 1.77 起支持；旧语法 `cargo:`（单冒号）仍然兼容。新语法区分了「指令」和「自定义元数据」（`cargo::metadata=key=value`）。要写 `cargo::` 的包，`rust-version` 要 ≥ 1.77。

> ⚠️ 坑：不写任何 `rerun-if-changed`，Cargo 会在包内**任何文件**变化时重跑 build.rs；写了就只关心那些文件。写了一个**不存在**的文件路径，会导致每次都重跑（见 Cargo FAQ）。

---

## 14.11（扩展）`.cargo/config.toml`

Cargo 会从当前目录往上逐级查找 `.cargo/config.toml`，再合并 `$CARGO_HOME/config.toml`（用户级，如 `~/.cargo/config.toml`）；越靠近当前目录优先级越高。

```toml
# 项目根/.cargo/config.toml
[alias]
ck = "check --all-targets"           # cargo ck
rr = "run --release"

[build]
target-dir = "/tmp/c14/tdir"          # 改 target 位置
# rustflags = ["-C", "target-cpu=native"]

[env]
MY_VAR = "from-config"                # 为 cargo run/build 设置环境变量

[net]
git-fetch-with-cli = true             # 用系统 git，而不是内置 libgit2（走公司代理/SSH 时有用）
offline = false

[target.x86_64-unknown-linux-gnu]
linker = "x86_64-linux-gnu-gcc"       # 交叉编译时指定链接器

[registries.my-registry]
index = "sparse+https://my.registry.example/index/"
```

我验证了 `[alias]`：写入 `ck = "check --all-targets"` 后，`cargo ck` 成功执行了 `cargo check --all-targets`。

> ⚠️ 坑：`CARGO_TARGET_DIR` 环境变量优先于 config 里的 `build.target-dir`（我本机验证时就遇到了：设置了环境变量，config 里的目录没有被创建）。

> ⚠️ 坑：`cargo config get` 在稳定版里不可用（我实测报 `the cargo config command is unstable, and only available on the nightly channel of Cargo`）。想知道配置是否生效，用 `cargo build -v` 或直接试。

### 镜像、替代仓库（中国大陆用户常用）

> 🛠️ 社区实践：下载 crates.io 慢，可用镜像（以 rsproxy.cn 为例；中科大 ustc、清华 tuna 的写法相同，仅 URL 不同）。写进 `~/.cargo/config.toml`：

```toml
[source.crates-io]
replace-with = 'rsproxy-sparse'
[source.rsproxy]
registry = "https://rsproxy.cn/crates.io-index"
[source.rsproxy-sparse]
registry = "sparse+https://rsproxy.cn/index/"
[registries.rsproxy]
index = "https://rsproxy.cn/crates.io-index"
[net]
git-fetch-with-cli = true
```

我把这段放进项目 `.cargo/config.toml` 后执行 `cargo fetch`，真实输出表明镜像生效、解析并下载成功：

```text
    Updating `rsproxy-sparse` index
     Locking 7 packages to latest Rust 1.97.1 compatible versions
 Downloading crates ...
  Downloaded serde_core v1.0.229 (registry `rsproxy-sparse`)
```

> ⚠️ 坑：**通过镜像不能 `cargo publish`**。发布要还原为官方 crates.io（`--registry crates-io` 或去掉 replace-with）；镜像域名随时间变化，具体以镜像站公告为准。

**替代仓库（alternative registries）**：公司私有仓库在 `[registries.name]` 里配好 index，依赖处写 `registry = "name"`，发布用 `cargo publish --registry name`，token 用 `cargo login --registry name`。

---

## 14.12（扩展）`cargo vendor` 与离线构建

```bash
cargo vendor /tmp/c14/vend      # 把所有依赖源码复制到该目录
```

真实输出末尾（cargo 会告诉你该往 config 里加什么）：

```text
[source.crates-io]
replace-with = "vendored-sources"

[source.vendored-sources]
directory = "/tmp/c14/vend"
```

把这段放进 `.cargo/config.toml`，之后就可以 `cargo build --offline`（完全不访问网络）。用途：内网构建、保证依赖不会从上游消失、可审计。`cargo fetch` + `--offline` 是更轻量的离线方案（缓存在 `~/.cargo/registry`）。

---

## 14.13（扩展）MSRV、edition 升级

- `rust-version = "1.85"`：声明最低版本；版本不够时 cargo 直接拒绝（见 14.2 的真实错误）。resolver 3 选依赖版本时会参考它。
- 升级 edition：先 `cargo fix --edition`，它会改写不兼容的代码；**它不会自动改 `Cargo.toml` 里的 `edition`**。我在沙盒里对 2021 的包运行，输出里有 `Migrating src/main.rs from 2021 edition to 2024`，之后 `Cargo.toml` 仍是 `edition = "2021"`，要你**手动改成 `"2024"`** 再验证。详见 [x07-editions-and-new-features.md](x07-editions-and-new-features.md)。
- 用 `cargo +1.85.0 check` 验证 MSRV（需要 rustup）；Homebrew 安装的 Rust 没有 `+toolchain` 语法，可用 `cargo-msrv` 之类的工具或 CI 里 rustup `[未验证]`。

---
## 速查表

| 想做什么 | 写法/关键字 | 见哪一节 |
|---|---|---|
| 发布构建 | `cargo build --release` | 14.1 |
| 改 profile 默认值 | `[profile.release] opt-level = 3 / lto / strip / panic` | 14.1 |
| 自定义 profile | `[profile.x] inherits = "release"` + `--profile x` | 14.1 |
| 只让依赖更优化 | `[profile.dev.package."*"] opt-level = 3` | 14.1 |
| 写文档注释 | `///`（后面的项）、`//!`（所在的项） | 14.2 |
| 文档里的小节约定 | `# Examples` `# Panics` `# Errors` `# Safety` | 14.2 |
| 文档测试 | `cargo test --doc`（仅 lib） | 14.2 |
| 文档里链接到别的项 | ``[`Name`]``（intra-doc link） | 14.2 |
| 隐藏/内联文档项 | `#[doc(hidden)]` / `#[doc(inline)]` | 14.2 |
| 强制要求文档 | `#![warn(missing_docs)]` | 14.2 |
| 整理公共 API | `pub use` / `pub mod prelude` | 14.2 |
| 登录 crates.io | `cargo login`，CI 用 `CARGO_REGISTRY_TOKEN` | 14.2 |
| 发布前检查 | `cargo package --list`、`cargo publish --dry-run` | 14.2 |
| 发布 | `cargo publish`（永久！） | 14.2 |
| 撤回版本 | `cargo yank --version x.y.z [--undo]` | 14.2 |
| 防误发布 | `publish = false` | 14.2 |
| 新建工作空间 | 根 `[workspace] members=[..] resolver="3"` | 14.3 |
| 成员间依赖 | `dep = { path = "../dep" }` | 14.3 |
| 只测某个成员 | `cargo test -p 名字` / `--workspace` | 14.3 |
| 统一依赖版本 | `[workspace.dependencies]` + `dep.workspace = true` | 14.3 |
| 统一元数据 | `[workspace.package]` + `version.workspace = true` | 14.3 |
| 统一 lint | `[workspace.lints]` + `[lints] workspace = true` | 14.3 |
| 安装工具 | `cargo install 名字 [--locked] [--force]` | 14.4 |
| 装本地/git | `--path .` / `--git URL [--tag/--rev]` | 14.4 |
| 已安装列表/卸载 | `cargo install --list` / `cargo uninstall` | 14.4 |
| 自定义子命令 | PATH 上放 `cargo-xxx`，`cargo xxx` | 14.5 |
| 列出所有子命令 | `cargo --list` | 14.5 / 14.6 |
| 加依赖 | `cargo add x --features f [--dev/--build/--optional]` | 14.6 |
| 看重复依赖 | `cargo tree -d` | 14.6 |
| 谁拉进了它 | `cargo tree -i x` | 14.6 |
| 版本要求 | `^ ~ * = >= ,` | 14.7 |
| 可选依赖/feature | `optional = true`、`[features]`、`dep:x`、`x?/f` | 14.7 |
| 改名依赖 | `new = { package = "old", version = ".." }` | 14.7 |
| 平台相关依赖 | `[target.'cfg(windows)'.dependencies]` | 14.7 |
| 临时替换依赖 | `[patch.crates-io]` | 14.7 |
| 条件编译 | `#[cfg(..)]` / `cfg!(..)` / `#[cfg_attr(..)]` | 14.9 |
| 取编译期变量 | `env!` / `option_env!`（运行期 `std::env::var`） | 14.9 |
| 构建脚本 | `build.rs` + `println!("cargo::...")` | 14.10 |
| 别名/镜像/linker | `.cargo/config.toml` | 14.11 |
| 离线构建 | `cargo vendor` / `--offline` | 14.12 |
| 最低 Rust 版本 | `rust-version = "1.85"` | 14.13 |
| 升级 edition | `cargo fix --edition` + 手改 `edition` | 14.13 |

## 常见编译错误

本章的错误大多是 cargo 报的，没有 `E` 编号。以下都是我真实遇到的原文。

| 错误 | 含义/触发 | 修复 |
|---|---|---|
| `error[E0603]: module \`kinds\` is private` | 通过 `art::kinds::..` 访问了私有模块（触发见 14.2 的 compile_fail） | 用 `pub use` 导出的路径，或把模块改 `pub` |
| `error: no library targets found in package \`bs\`` | 在只有 `main.rs` 的包里运行 `cargo test --doc` | 把逻辑抽到 `src/lib.rs` |
| `error: no token found, please run \`cargo login\`` | `cargo publish`/`yank` 前没有登录 | `cargo login` 或设置 `CARGO_REGISTRY_TOKEN` |
| ``error: readme `README.md` does not appear to exist`` | `readme = "README.md"` 但文件不存在 | 创建文件或删字段 |
| `error: rustc 1.97.1 is not supported by the following package` | 当前 rustc 低于 `rust-version` | 升级工具链或降低声明（前提是真能编译） |
| `warning: virtual workspace defaulting to \`resolver = "1"\`` | 虚拟工作空间没写 `resolver` | 写 `resolver = "3"` |
| ``error: environment variable `X` not defined at compile time`` | `env!("X")` 的变量缺失 | 用 `option_env!`，或设置变量 |
| `error: duplicate key` | `Cargo.toml` 里同一个表 `[dependencies]` 写了两次 | 合并成一个表 |
| ``error: the crate `x` could not be found in registry index.`` | `cargo add` 的包名不存在 | 检查拼写，`cargo info x` |
| ``error: the package 'app' does not contain this feature: nofeat`` | `--features` 指定了不存在的 feature | 看 `[features]` |
| `warning: unresolved link to ...`（`rustdoc::broken_intra_doc_links`） | 文档里 ``[`name`]`` 找不到 | 改成正确路径 |

## 动手实验

1. `cargo run -p lab --bin c14_profiles`，再加 `--release` 运行，对比步骤 6 与步骤 8。
2. 改仓库根 `Cargo.toml` 的 `[profile.dev] opt-level = 3`，不带 `--release` 再运行，观察耗时（试完改回 0）。
3. `cargo run -p lab --bin c14_features --features c14-all`，再去掉 `c14-fancy` 的蕴含关系验证。
4. 把 `c14_reexport` 的 `pub mod kinds` 改成 `mod kinds`，写 `art::kinds::PrimaryColor` 触发 E0603。
5. 用 `C14_DEMO=hello C14_COMPILE=x cargo run -p lab --bin c14_cfg_and_env` 区分编译期与运行期变量。
6. 在 `/tmp` 沙盒里照着 14.3 重打命令，创建工作空间，运行 `cargo tree -d`、`cargo test -p add_one`。
7. 做一个 `cargo-hello`，在其中打印 `$CARGO` 与参数，用 `cargo hello x y` 调用。
8. 在沙盒库里写一个带 `# Examples` 的函数，故意把 `assert_eq!` 写错，`cargo test --doc` 观察失败。

## 自测题

**1. `cargo build` 与 `cargo build --release` 在溢出行为上有什么区别？**

<details><summary>答案</summary>

dev 默认开启 `overflow-checks`，溢出 panic；release 默认关闭，静默回绕（二进制补码）。需要确定行为时用 `checked_*` / `wrapping_*` / `saturating_*`。

</details>

**2. 为什么 `cargo test --doc` 在只有 `main.rs` 的包里不能用？**

<details><summary>答案</summary>

文档测试只对库目标运行。bin 目标的代码块不会被收集。把逻辑抽到 `lib.rs`。

</details>

**3. `pub use` 解决什么问题？**

<details><summary>答案</summary>

让公共 API 的路径与内部模块结构解耦：内部可以深层分模块，对外在顶层再导出，使用者写短路径，且内部重构不破坏使用者。

</details>

**4. 发布错了一个版本，能删除吗？**

<details><summary>答案</summary>

不能。`cargo yank --version x.y.z` 阻止新的依赖解析选中它，已有 `Cargo.lock` 的项目仍然可用；`--undo` 恢复。泄漏了密钥要先吊销密钥。

</details>

**5. 工作空间里为什么只有一个 `Cargo.lock` 与一个 `target/`？**

<details><summary>答案</summary>

保证所有成员使用同一份依赖版本，并共享编译产物，避免重复编译。成员之间要互相使用必须写 `path` 依赖。

</details>

**6. features 为什么必须是「可加的」？**

<details><summary>答案</summary>

依赖图里同一个 crate 的 features 会被所有使用者合并（统一）。如果 feature 互斥或会移除功能，别的 crate 开启它就会改变你的行为。

</details>

**7. `cargo install` 装什么？装到哪里？**

<details><summary>答案</summary>

只能装带二进制目标的包；默认 release 模式编译，输出到 `$CARGO_HOME/bin`（默认 `~/.cargo/bin`），需要在 `PATH` 中。

</details>

**8. `cargo hello` 是怎么工作的？**

<details><summary>答案</summary>

cargo 在内置命令里找不到 `hello` 时，到 `PATH` 里找 `cargo-hello` 可执行文件并运行它，第一个参数是子命令名。

</details>

**9. `env!` 与 `std::env::var` 的区别？**

<details><summary>答案</summary>

`env!` 在编译期读取并固化进二进制，变量缺失则编译失败；`std::env::var` 在运行期读取，返回 `Result`。

</details>

**10. 想让 dev 构建里的依赖优化而自己的代码不优化，怎么写？**

<details><summary>答案</summary>

```toml
[profile.dev.package."*"]
opt-level = 3
```

</details>

## 关键词索引

- `[alias]` → 14.11
- `authors`/`categories`/`keywords`/`readme`/`repository`/`description`/`license` → 14.2、14.7
- `build.rs`、`cargo::rerun-if-changed`、`cargo::rustc-env`、`cargo::rustc-cfg`、`OUT_DIR` → 14.10
- `cargo add/remove/update/tree/check/build/run/test/bench/doc/fmt/clippy/fix/clean` → 14.6
- `cargo --list` → 14.5
- `cargo install`（`--path/--git/--locked/--force/--root/--list`）、`cargo uninstall` → 14.4
- `cargo login`、`cargo logout`、`cargo owner` → 14.2
- `cargo metadata`、`cargo vendor`、`cargo fetch` → 14.6、14.12
- `cargo package --list`、`cargo publish --dry-run` → 14.2
- `cargo yank`（`--undo`） → 14.2
- `cfg!`、`#[cfg]`、`#[cfg_attr]` → 14.9
- `codegen-units`、`lto`、`opt-level`、`panic`、`strip`、`debug`、`overflow-checks`、`inherits` → 14.1
- `default-members`、`resolver`、`[workspace.dependencies]`、`[workspace.package]`、`[workspace.lints]` → 14.3
- `dep:`、`pkg?/feat`、`[features]`、`optional` → 14.7
- `#[doc(hidden)]`、`#[doc(inline)]`、`#![warn(missing_docs)]`、intra-doc link → 14.2
- `env!`、`option_env!`、`CARGO_PKG_*`、`CARGO_MANIFEST_DIR`、`CARGO_TARGET_DIR`、`RUSTFLAGS`、`CARGO_HOME` → 14.9
- `[lints]` → 14.7
- `[patch]`、`[replace]` → 14.7
- `pub use` → 14.2
- `rust-version`（MSRV） → 14.13
- SemVer、破坏性变更 → 14.2
- `//!`、`///` → 14.2

## 扩展阅读

- 官方：[The Cargo Book](https://doc.rust-lang.org/cargo/)、[Profiles](https://doc.rust-lang.org/cargo/reference/profiles.html)、[Features](https://doc.rust-lang.org/cargo/reference/features.html)、[Workspaces](https://doc.rust-lang.org/cargo/reference/workspaces.html)、[Build Scripts](https://doc.rust-lang.org/cargo/reference/build-scripts.html)、[SemVer Compatibility](https://doc.rust-lang.org/cargo/reference/semver.html)、[Config](https://doc.rust-lang.org/cargo/reference/config.html)、[Cargo FAQ](https://doc.rust-lang.org/cargo/faq.html)
- rustdoc：[The rustdoc book](https://doc.rust-lang.org/rustdoc/)
- 社区：[Rust API Guidelines](https://rust-lang.github.io/api-guidelines/)（发布前的清单）、[cargo-semver-checks](https://crates.io/crates/cargo-semver-checks)、[cargo-binstall](https://github.com/cargo-bins/cargo-binstall)、[cargo-deny](https://github.com/EmbarkStudios/cargo-deny)、[cargo-nextest](https://nexte.st/)
- 本手册：[x04-toolchain-and-workflow.md](x04-toolchain-and-workflow.md)、[x07-editions-and-new-features.md](x07-editions-and-new-features.md)、[ch11-testing.md](ch11-testing.md)、[ch07-modules-and-packages.md](ch07-modules-and-packages.md)
