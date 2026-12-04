# 学习路线（Learning Path）

这是一条从 ch01 读到 ch21、再读 x01 到 x07 的顺序。每个阶段列出章节、演示程序、练习，以及可以轻读的部分。

**不跳过任何章节。** 读不懂的时候，先读下一章，回头再看。手册的 cheat 系列（[语法速查](cheat-01-syntax.md)、[选哪个类型](cheat-02-which-type.md)、[术语表](cheat-03-glossary.md)、[我记得有这个功能](cheat-04-i-remember-there-is.md)）随时可以打开。

## 怎么用这份路线

- 演示命令都在仓库根目录执行。`lab/` 的演示只依赖标准库，`lab-ext/` 的演示依赖第三方 crate。
- 章节开头的“阅读时间”来自各章标注，只是阅读时间。
- 练习有三类：每章的“动手实验”、“自测题”，以及 `exercises/` 里的练习题。`exercises/` 共 32 个模块、92 个测试，覆盖 ch03 到 ch17：`cargo test -p exercises` 会在 `todo!()` 处 panic，把实现补全后测试全部通过；`cargo test -p solutions` 是参考答案，能对照检查。
- 时间估计：下面每个阶段给出两个数字。前一个是各章阅读时间之和；后一个是按阅读时间的 1.5 倍估计的总时间，包括跑演示、做练习和重读。这个 1.5 倍是规划用的假设，不是实测数据。

## 时间计划

| 阶段 | 章节 | 阅读时间（合计） | 含演示与练习的估计 |
| --- | --- | --- | --- |
| 1. 入门 | ch01–ch07 | 约 8.5 小时 | 约 13 小时 |
| 2. 核心 | ch08–ch14 | 约 12.7 小时 | 约 19 小时 |
| 3. 进阶 | ch15–ch21 | 约 13 小时 | 约 20 小时 |
| 4. 专题 | x01–x07 | 约 10 小时（x02 无标注，按 1 小时估计） | 按需查阅 |

整个路线的阅读时间合计约 44 小时。每天读 1.5 小时的话，大约四到五周能读完前三个阶段。

## 阶段 1：入门（ch01–ch07）

目标：能写、能跑、能读懂所有权和模块。

| 顺序 | 章节 | 阅读时间 | 演示（`cargo run -p lab --bin …`） | 练习 |
| --- | --- | --- | --- | --- |
| 1 | [ch01 起步](ch01-getting-started.md) | 40 分钟 | `c00_hello`、`c01_env_info`、`c01_hello_anatomy`、`c01_main_exit_code` | 动手实验、自测题 |
| 2 | [ch02 猜数字游戏](ch02-guessing-game.md) | 60 分钟 | `c02_guess_game`、`c02_parse_and_match`、`c02_read_line`；`lab-ext` 的 `x02_guess_rand`、`x02_guess_book`（后者需要 `seq 1 100 \|` 管道输入） | 动手实验、自测题 |
| 3 | [ch03 常见概念](ch03-common-concepts.md) | 90 分钟 | `c03_*` 系列，包括 `c03_classics`（对应章末三个练习） | 章末练习、动手实验、自测题 |
| 4 | [ch04 所有权](ch04-ownership.md) | 90 分钟 | `c04_*` 系列，包括 `c04_ownership_move`、`c04_slices_strings` | 动手实验、自测题 |
| 5 | [ch05 结构体](ch05-structs.md) | 70 分钟 | `c05_*` 系列，包括 `c05_rectangle_methods`、`c05_default_builder` | 动手实验、自测题 |
| 6 | [ch06 枚举与 match](ch06-enums-and-match.md) | 100 分钟 | `c06_*` 系列，包括 `c06_match_patterns`、`c06_option_combinators` | 动手实验、自测题 |
| 7 | [ch07 模块与包](ch07-modules-and-packages.md) | 60 分钟 | `c07_modules`、`c07_packages_and_crates`、`c07_paths_and_use` | 动手实验、自测题 |

阶段 1 的综合演示：`p06_state_machine`（文档在 ch04 和 ch06 中引用）。

## 阶段 2：核心（ch08–ch14）

目标：能用集合、错误处理、泛型和 trait 写实际的程序，能测试、能发布。

| 顺序 | 章节 | 阅读时间 | 演示 | 练习 |
| --- | --- | --- | --- | --- |
| 8 | [ch08 集合](ch08-collections.md) | 90 分钟 | `c08_*` 系列（Vec、String、HashMap） | 动手实验、自测题 |
| 9 | [ch09 错误处理](ch09-error-handling.md) | 100 分钟 | `c09_*` 系列；综合 `p07_log_analyzer`（与 ch08 共用） | 动手实验、自测题 |
| 10a | [ch10 泛型](ch10-generics.md) | 60 分钟 | `c10_generic_basics`、`c10_const_generics`、`c10_monomorphization` | 动手实验、自测题 |
| 10b | [ch10 trait](ch10-traits.md) | 100 分钟 | `c10_trait_*` 系列；综合 `p04_plugin_inventory` | 动手实验、自测题 |
| 10c | [ch10 生命周期](ch10-lifetimes.md) | 120 分钟 | `c10_lifetime_*` 系列 | 动手实验、自测题 |
| 11 | [ch11 测试](ch11-testing.md) | 60 分钟 | `c11_test_basics`、`c11_test_control`、`c11_test_fixtures`、`c11_mock_trait` | 动手实验、自测题 |
| 12 | [ch12 I/O 项目](ch12-io-project.md) | 50 分钟 | 没有 `c12_*`，用综合 `p03_minigrep`；`lab-ext` 的 `e12_minigrep_clap` 是 clap 版本 | 动手实验、自测题、TDD 练习 |
| 13 | [ch13 闭包与迭代器](ch13-closures-iterators.md) | 90 分钟 | `c13_*` 系列，包括 `c13_iterator_adaptors_tour`、`c13_flagship_log_analyzer` | 动手实验、自测题 |
| 14 | [ch14 Cargo 与 crates.io](ch14-cargo-and-crates-io.md) | 90 分钟 | `c14_profiles`、`c14_doc_comments`、`c14_reexport`；`c14_features` 需要 `--features c14-all` | 动手实验、自测题 |

阶段 2 的注意点：

- ch10 分成三次读。泛型先读，trait 读到“对象安全”前停下，trait 的后半段留到第二次。生命周期先读文件开头的“速记卡”，其余按需回头。
- ch10-lifetimes 的型变、自引用结构和 `'static` 的细节可以留到第二遍。
- ch14 的 `Cargo.toml` 全解剖、`cargo vendor` 和 MSRV 可以先轻读，等真的要发布 crate 时再细看。

## 阶段 3：进阶（ch15–ch21）

目标：理解智能指针、并发、异步、模式、unsafe、宏，并写出一个多线程 Web 服务器。

| 顺序 | 章节 | 阅读时间 | 演示 | 练习 |
| --- | --- | --- | --- | --- |
| 15 | [ch15 智能指针](ch15-smart-pointers.md) | 90 分钟 | `c15_*` 系列，包括 `c15_box_dyn_trait`、`c15_ref_cycle_weak`、`c15_tree_arena` | 没有单独的自测题；用章末“该选哪个智能指针”表检验 |
| 16 | [ch16 并发](ch16-concurrency.md) | 150 分钟 | `c16_*` 系列；综合 `p02_worker_pool` | 选型指南、动手实验、自测题 |
| 17 | [ch17 异步](ch17-async.md) | 180 分钟 | `lab` 的 `c17_*` 系列；`lab-ext` 的 `a17_*` 系列（需要 tokio，例如 `cargo run -p lab-ext --bin a17_hello_runtime`） | 动手实验、自测题 |
| 18 | [ch18 面向对象](ch18-oop.md) | 60 分钟 | `c18_*` 系列；综合 `p01_expr_calculator` | 动手实验、自测题 |
| 19 | [ch19 模式](ch19-patterns.md) | 50 分钟 | `c19_*` 系列 | 动手实验、自测题 |
| 20a | [ch20 高级特性](ch20-advanced-features.md) | 90 分钟 | `c20_unsafe_basics`、`c20_ffi`、`c20_safe_wrapper`、`c20_advanced_traits` | 动手实验、自测题 |
| 20b | [ch20 宏](ch20-macros.md) | 80 分钟 | `c20_macro_rules`；过程宏 `cargo run -p macro-demo` | 动手实验、自测题 |
| 21 | [ch21 Web 服务器](ch21-web-server.md) | 90 分钟 | `c21_tcp_basics`、`c21_http_parse`、`c21_job_boxing`；综合 `p05_web_server` | 动手实验、自测题 |

阶段 3 的注意点：

- ch16 分三次读：①线程与通道；②锁与原子；③`Send`、`Sync` 和综合。
- ch17 第一遍读到 17.4 为止，17.5（`Future`、`Pin`、`Unpin` 的细节）第二遍再看。
- ch20 的 unsafe 章节里，iOS 实践笔记和 `union` 可以先跳读，之后做 FFI 项目时再回来。
- ch21 的附录 A–G 当作字典，用到再查。

## 阶段 4：专题（x01–x07）

这些章节不是线性的，按需查阅。第一遍至少浏览一次目录，知道每个主题在哪里。

| 章节 | 阅读时间 | 演示 | 怎么用 |
| --- | --- | --- | --- |
| [x01 惯用法与反模式](x01-idioms-and-patterns.md) | 90 分钟 | `i01_newtype` 到 `i22_state_machine_enum`（`lab/src/bin/i*`） | 写完代码后对照反模式表检查 |
| [x02 标准库巡览](x02-std-tour.md) | 文档未标注，按 60 分钟估计 | `s01_fmt_traits` 到 `s24_error_ffi_panic`（`lab/src/bin/s*`） | 按模块名逐个查 |
| [x03 社区 crate](x03-community-crates.md) | 120 分钟，按需阅读 | `lab-ext` 的 `e01_serde_basics` 起的 `e*` 系列，依赖第三方 crate | 选型时读“如何评估一个 crate” |
| [x04 工具链与工作流](x04-toolchain-and-workflow.md) | 60 分钟，可跳读 | 没有专门的 lab 演示 | 对照自己项目的 `rustfmt.toml`、`[lints]` 配置 |
| [x05 调试与性能](x05-debugging-and-performance.md) | 80 分钟，可跳读 | `d05_dbg_and_panic`、`d05_drop_trace`、`d05_lldb_playground`、`d05_overflow_and_sizes`、`d05_timing_blackbox`；`lab-ext` 的 `d05_tracing` | 遇到 panic 或性能问题时查 |
| [x06 编译错误博物馆](x06-error-museum.md) | 通读约 2 小时，更适合当字典 | `errors/` 下 186 个展品；`rustc --edition 2024 --crate-type lib errors/e0382_use_after_move.rs` 会失败，`errors/fixed/` 下是修正版 | 遇到错误码时按码查；`tools/check_errors.sh` 校验展品 |
| [x07 版次与新特性](x07-editions-and-new-features.md) | 60 分钟 | 没有专门的 lab 演示 | 升级 Rust 或迁移 edition 时读 |

## 第一遍怎么读得轻

没有需要跳过的章节。下面这些部分第一遍可以快速读，不必停下来做练习：

- ch04 的 Drop 顺序细节和 `mem::take` 等技巧。
- ch10-traits 的 GAT、`impl Trait` 的 RPITIT 和 `as_any` 向下转型。
- ch10-lifetimes 的型变与 `'static` 的各种形态。
- ch15 的 `OnceCell`、`LazyCell`、`Pin` 速览。
- ch16 的 `thread_local!`、`Barrier` 和 `Condvar` 的细节。
- ch17 的 `Pin`、`Unpin`、async trait 的 `Send` 问题。
- ch20 的 unsafe 与 C 互操作的细节，以及过程宏的实现部分。
- x03 和 x06 中与你当前项目无关的 crate 与错误码。

`exercises/` 的 92 个测试覆盖 ch03 到 ch17。建议每章读完后先在 `exercises/` 做对应模块，再用 `solutions/` 对照。
