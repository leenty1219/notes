# 我记得有这个功能，但忘了名字（I Remember There Is...）

这一页按“情境”组织。先找到你现在想做的事，再看它对应的功能名、可以搜索的关键词，以及应该翻哪一章。不需要记住任何名字。

用法：

- 对着“情境”那一列找。情境是你脑子里的话，比如“想把 Vec 变成 HashMap”。
- 功能名是 Rust 里的正式叫法，搜索时用关键词。
- 关键词可以直接在 `docs/` 里用 `grep` 搜索，例如 `grep -rn "collect" docs/`。

## 1. 类型之间的转换

| 情境（你想做的事） | 功能名 | 关键词 | 见哪一节 |
| --- | --- | --- | --- |
| 想把 `Vec` 变成 `HashMap` | 迭代器 `collect` 到 `HashMap` | `collect`、`FromIterator`、`HashMap` | [ch13 §13.2.5](ch13-closures-iterators.md) |
| 想把 `Vec` 变成 `HashSet` 或 `BTreeSet` | 迭代器 `collect` 到集合 | `collect`、`HashSet` | [ch13 §13.2.5](ch13-closures-iterators.md) |
| 想把一组 `Result` 变成一个 `Result<Vec<_>>` | `collect::<Result<Vec<_>, _>>()` | `collect`、`Result`、短路 | [ch09 §9.2](ch09-error-handling.md) |
| 想把 `&str` 变成数字 | `parse::<T>()` | `parse`、`FromStr` | [ch03 §3.2 parse](ch03-common-concepts.md) |
| 想把 `&str` 变成 `String`，或反过来 | `to_string()`、`to_owned()`、`as_str()` | `to_string`、`as_str`、`String` | [ch08 §8.2](ch08-collections.md) |
| 想把 `Vec` 变成切片 | `&v[..]`、`as_slice()` | `as_slice`、切片 | [ch08 §8.1.9](ch08-collections.md) |
| 想把 `Vec` 变成 `Box<[T]>` | `into_boxed_slice()` | `into_boxed_slice`、`Box<[T]>` | [ch15 §15.1](ch15-smart-pointers.md) |
| 想把 `Option` 变成 `Result` | `ok_or(err)`、`ok_or_else(..)` | `ok_or`、组合子 | [ch06 §6.1](ch06-enums-and-match.md) |
| 想把 `Result` 变成 `Option`，丢掉错误 | `.ok()` | `ok` | [ch09 §9.2](ch09-error-handling.md) |
| 想把一个整数安全地变成更小的整数 | `u8::try_from(x)`、`try_into()` | `TryFrom`、`try_into` | [ch03 §3.2 类型转换](ch03-common-concepts.md) |
| 想把整数变成 `char`，或 `char` 变成整数 | `char::from_u32(n)`、`c as u32` | `from_u32`、`as`、`char` | [ch08 §8.2.9](ch08-collections.md)、[ch03 §3.2](ch03-common-concepts.md) |
| 想让一个转换能用 `.into()` | 实现 `From<T>` | `From`、`Into` | [ch09 §9.2.7](ch09-error-handling.md) |
| 想把错误自动转换成另一种错误 | `?` 配合 `From` | `?`、`From::from` | [ch09 §9.2.7](ch09-error-handling.md) |
| 想从一个 `Box<T>` 里把值拿出来 | 解引用移动 `*b` | `Box`、解引用 | [ch15 §15.1](ch15-smart-pointers.md) |

## 2. 忘了语法怎么写

| 情境 | 功能名 | 关键词 | 见哪一节 |
| --- | --- | --- | --- |
| 忘了生命周期语法 `'a` 怎么写 | 生命周期标注 | `'a`、`lifetime`、`expected named lifetime` | [ch10-lifetimes 速记卡](ch10-lifetimes.md) |
| 忘了 `'_` 和 `'static` 什么时候用 | 匿名生命周期、静态生命周期 | `'_`、`'static` | [ch10-lifetimes](ch10-lifetimes.md) |
| 忘了 `for<'a>` 是什么 | 高阶 trait 约束 (HRTB) | `for<'a>`、`HRTB` | [ch10-lifetimes](ch10-lifetimes.md) |
| 忘了 `f::<i32>()` 的写法 | turbofish | `turbofish`、`::<>` | [ch10-generics](ch10-generics.md) |
| 忘了 `where` 子句怎么写 | `where` 约束 | `where`、`bound` | [ch10-traits](ch10-traits.md) |
| 忘了 `impl Trait` 在参数和返回位置有什么区别 | 参数位置与返回位置的 `impl Trait` | `impl Trait`、`-> impl` | [ch10-traits](ch10-traits.md) |
| 忘了 trait 的默认方法怎么写 | trait 默认实现 | `default`、`trait` | [ch10-traits](ch10-traits.md) |
| 忘了 `?` 能用在哪里 | `?` 运算符的使用范围 | `?`、`Option`、`main` | [ch09 §9.2.8](ch09-error-handling.md) |
| 忘了 `let ... else` 怎么写 | let-else | `let else` | [ch06 §6.3](ch06-enums-and-match.md) |
| 忘了 `matches!` 是什么 | 布尔的模式匹配宏 | `matches!` | [ch06 §6.2](ch06-enums-and-match.md) |
| 忘了怎么跳出外层循环 | 循环标签 | `'outer:`、`break 'outer` | [ch03 §3.5](ch03-common-concepts.md) |
| 忘了 `loop` 怎么返回值 | `break` 带值 | `break value`、`loop` | [ch03 §3.5](ch03-common-concepts.md) |
| 忘了闭包能不能修改变量 | `Fn`、`FnMut`、`FnOnce` | `Fn`、`FnMut`、`FnOnce` | [ch13 §13.1.4](ch13-closures-iterators.md) |
| 忘了怎么把闭包存进结构体 | 结构体持有闭包 | `F: Fn`、`Box<dyn Fn>` | [ch13 §13.1.6](ch13-closures-iterators.md) |
| 忘了怎么返回一个闭包 | `impl Fn` 与 `Box<dyn Fn>` | `impl Fn`、`Box<dyn Fn>` | [ch13 §13.1.5](ch13-closures-iterators.md) |
| 忘了 `struct` 的更新语法 | 结构体更新语法 | `..other`、struct update | [ch05 §5.1](ch05-structs.md) |
| 忘了怎么给元组起名字 | 元组结构体 | `struct P(i32, i32)` | [ch05 §5.1](ch05-structs.md) |
| 忘了怎么写关联常量 | 关联常量 | `const`、`impl` | [ch05 §5.3](ch05-structs.md) |
| 忘了宏的重复写法 `$(...),*` | 宏的重复 | `$(...)*`、`$(...),*` | [ch20-macros 重复](ch20-macros.md) |
| 忘了宏的片段说明符 `$x:expr` | 片段说明符 | `expr`、`ident`、`ty`、`tt` | [ch20-macros 片段说明符](ch20-macros.md) |
| 忘了 `use` 怎么写嵌套路径 | 嵌套路径 | `use a::{b, c}` | [ch07 §7.4](ch07-modules-and-packages.md) |
| 忘了只为调用 trait 方法而导入它 | 匿名导入 | `use Trait as _` | [ch07 §7.4](ch07-modules-and-packages.md) |
| 忘了 `pub(crate)` 是什么意思 | 可见性修饰符 | `pub(crate)`、`pub(super)` | [ch07 §7.2](ch07-modules-and-packages.md) |

## 3. 格式化与打印

| 情境 | 功能名 | 关键词 | 见哪一节 |
| --- | --- | --- | --- |
| 想打印 `Debug` 输出，比如 `Vec` 或结构体 | `{:?}` 配合 `#[derive(Debug)]` | `derive(Debug)`、`{:?}` | [ch05 §5.2](ch05-structs.md) |
| 想打印多行、带缩进的 `Debug` 输出 | `{:#?}` | `{:#?}` | [ch05 §5.2](ch05-structs.md) |
| 想给用户看的输出 | 实现 `fmt::Display` | `Display`、`fmt::Formatter` | [ch05 补充](ch05-structs.md) |
| 想打印变量名和它的值，用于调试 | `dbg!` | `dbg!` | [ch03 §3.4](ch03-common-concepts.md)、[x05 §2.1](x05-debugging-and-performance.md) |
| 想输出到标准错误（stderr） | `eprintln!` | `eprintln!`、stderr | [ch12](ch12-io-project.md) |
| 想把格式化的字符串存进变量 | `format!` | `format!`、`String` | [ch20-macros 标准库宏速查](ch20-macros.md) |
| 想补零或指定进制 | 格式说明符 `{:08b}`、`{:#x}` | `{:08b}`、`{:#x}`、格式化 | [ch03 格式化](ch03-common-concepts.md) |
| 想控制宽度和小数位数 | `{:>8.2}`、`{:>w$}` | `width`、`precision`、`$` | [ch03 格式化](ch03-common-concepts.md) |
| 想打印某个类型占多少字节 | `size_of::<T>()` | `size_of`、`align_of` | [x05 size_of](x05-debugging-and-performance.md)、[ch05 补充四](ch05-structs.md) |

## 4. 共享、可变性与并发

| 情境 | 功能名 | 关键词 | 见哪一节 |
| --- | --- | --- | --- |
| 想让多个地方共享同一个值（单线程） | `Rc<T>` | `Rc`、`strong_count` | [ch15 §15.4](ch15-smart-pointers.md) |
| 想让多个线程共享同一个值 | `Arc<T>` | `Arc`、`Send`、`Sync` | [ch16](ch16-concurrency.md) |
| 想在 `&self` 方法里修改字段 | `Cell<T>`、`RefCell<T>` | `Cell`、`RefCell`、内部可变性 | [ch15 §15.5](ch15-smart-pointers.md) |
| 想在多线程里修改同一个值 | `Mutex<T>` | `Mutex`、`lock`、`MutexGuard` | [ch16 §16.3](ch16-concurrency.md) |
| 想在多线程里只改一个计数器 | 原子类型 | `AtomicUsize`、`Ordering` | [ch16 §16.3](ch16-concurrency.md) |
| 想开一个线程并等它的结果 | `thread::spawn` 和 `join` | `spawn`、`join`、`JoinHandle` | [ch16 §16.1](ch16-concurrency.md) |
| 想让线程借用局部变量 | 作用域线程 | `thread::scope`、`scope` | [ch16 §16.1](ch16-concurrency.md) |
| 想在线程之间传消息 | 通道 | `mpsc::channel`、`sync_channel` | [ch16 §16.2](ch16-concurrency.md) |
| 想让一个 `static` 只初始化一次 | 惰性初始化 | `LazyLock`、`OnceLock`、`LazyCell` | [ch16](ch16-concurrency.md)、[ch15 速览](ch15-smart-pointers.md) |
| 想让一个值被多处引用，但不延长它的寿命 | 引用 `&T`；需要共享且可打破环时用 `Weak` | `Weak`、`upgrade`、引用 | [ch15 §15.6](ch15-smart-pointers.md) |
| 想同时等几个异步任务 | `join!`、`select!` | `join!`、`select!`、`JoinSet` | [ch17 §17.3](ch17-async.md) |
| 想给异步操作设一个超时 | `tokio::time::timeout` | `timeout`、`Duration` | [ch17 §17.3](ch17-async.md) |
| 想同时运行很多个异步任务 | `tokio::spawn` 和 `JoinSet` | `spawn`、`JoinSet`、`join_next` | [ch17 §17.2](ch17-async.md) |
| 想在异步代码里调用阻塞函数 | `spawn_blocking` | `spawn_blocking` | [ch17 §17.2](ch17-async.md) |
| 想取消一个异步任务 | 丢弃 future 或 `abort()` | `abort`、`cancel` | [ch17 §17.2](ch17-async.md)、[ch17 §17.3](ch17-async.md) |

## 5. 错误处理与模式匹配

| 情境 | 功能名 | 关键词 | 见哪一节 |
| --- | --- | --- | --- |
| 想给一个错误加上“在做什么”的上下文 | `anyhow` 的 `context` | `context`、`anyhow` | [x03 §4.1](x03-community-crates.md) |
| 想为库定义错误类型，并自动实现 `Error` | `thiserror` | `thiserror`、`#[error]`、`#[from]` | [x03 §4.2](x03-community-crates.md) |
| 想让错误类型能取到底层原因 | `Error::source()` | `source`、错误链 | [ch09 §9.2](ch09-error-handling.md) |
| 想让 `main` 返回错误并设置退出码 | `main() -> Result<(), E>`、`ExitCode` | `ExitCode`、`main` | [ch09 §9.2](ch09-error-handling.md) |
| 想在 `panic` 时看到回溯 | `RUST_BACKTRACE=1` | `RUST_BACKTRACE`、backtrace | [x05 §1.2](x05-debugging-and-performance.md) |
| 想忽略结构体里的一部分字段 | 模式中的 `..` | `..`、解构 | [ch19 §19.3](ch19-patterns.md) |
| 想匹配切片的第一个和最后一个元素 | 切片模式 | `[first, .., last]`、`[head, rest @ ..]` | [ch19 §19.4](ch19-patterns.md) |
| 想匹配一个范围，同时把值绑定到变量 | `@` 绑定 | `x @ 1..=9` | [ch19 §19.3](ch19-patterns.md) |
| 想在 `if` 里同时写几个 `let` 条件 | let 链 | `if let ... && ...` | [ch19 §19.5](ch19-patterns.md) |
| 想知道某个枚举 `match` 为什么不通过 | 穷尽性检查 | `non-exhaustive patterns`、`_` | [ch06 §6.2](ch06-enums-and-match.md) |
| 想让枚举以后能加变体而不破坏外部代码 | `#[non_exhaustive]` | `non_exhaustive` | [ch05 补充三](ch05-structs.md) |

## 6. 集合与迭代器

| 情境 | 功能名 | 关键词 | 见哪一节 |
| --- | --- | --- | --- |
| 想给 `Vec` 去掉相邻的重复元素 | `dedup`、`dedup_by_key` | `dedup` | [ch08 §8.1.8](ch08-collections.md) |
| 想按条件删除 `Vec` 里的元素 | `retain`、`extract_if` | `retain`、`extract_if` | [ch08 §8.1.8](ch08-collections.md) |
| 想取出 `Vec` 的一段并保留剩下的 | `drain`、`split_off` | `drain`、`split_off` | [ch08 §8.1.8](ch08-collections.md) |
| 想按某个字段排序 | `sort_by_key`、`sort_by` | `sort_by_key`、`sort_by` | [ch08 §8.1.9](ch08-collections.md) |
| 想把一个浮点数 `Vec` 排序 | `sort_by(|a, b| a.total_cmp(b))` | `total_cmp`、`partial_cmp` | [ch13 §13.2.11](ch13-closures-iterators.md) |
| 想每两个元素一组、或滑动取窗口 | `chunks`、`windows` | `chunks`、`windows` | [ch08 §8.1.9](ch08-collections.md) |
| 想在遍历时拿到下标 | `enumerate` | `enumerate` | [ch13 §13.2.3](ch13-closures-iterators.md) |
| 想把两个序列配对 | `zip` | `zip`、`unzip` | [ch13 §13.2.3](ch13-closures-iterators.md) |
| 想找到第一个满足条件的元素的位置 | `position` | `position`、`find` | [ch13 §13.2.4](ch13-closures-iterators.md) |
| 想统计 `HashMap` 中某个键出现的次数 | `entry(..).or_insert(0)` | `entry`、`or_insert` | [ch08](ch08-collections.md) |
| 想让自定义结构能当 `HashMap` 的键 | `#[derive(Hash, PartialEq, Eq)]` | `Hash`、`Eq`、自定义键 | [ch08](ch08-collections.md) |
| 想让 `HashMap` 按键有序遍历 | 改用 `BTreeMap` | `BTreeMap`、有序 | [ch08 §8.5](ch08-collections.md) |
| 想取区间内的键 | `BTreeMap::range` | `range` | [ch08 §8.5](ch08-collections.md) |
| 想从迭代器里提前停下来 | `take_while`、`find`、`any`、`all` | `take_while`、`any`、`all` | [ch13 §13.2.3](ch13-closures-iterators.md) |
| 想让迭代器惰性执行、一次只做一步 | 适配器是惰性的 | `lazy`、适配器、消费者 | [ch13 §13.2.10](ch13-closures-iterators.md) |
| 想自己写一个迭代器 | 实现 `Iterator` | `impl Iterator`、`next` | [ch13 §13.2.6](ch13-closures-iterators.md) |
| 想让自己的类型能用在 `for` 循环里 | 实现 `IntoIterator` | `IntoIterator`、`for` | [ch13 §13.2.7](ch13-closures-iterators.md) |

## 7. 测试、模块与 Cargo

| 情境 | 功能名 | 关键词 | 见哪一节 |
| --- | --- | --- | --- |
| 想写一个测试函数 | `#[test]` | `#[test]`、`cargo test` | [ch11 §11.1](ch11-testing.md) |
| 想测试“应该 panic” | `#[should_panic]` | `should_panic`、`expected` | [ch11 §11.1.5](ch11-testing.md) |
| 想让测试函数能用 `?` | 测试返回 `Result<(), E>` | `Result`、测试 | [ch11 §11.1.6](ch11-testing.md) |
| 想只运行一个测试 | `cargo test 名字` | `cargo test`、过滤 | [ch11 §11.2.3](ch11-testing.md) |
| 想看测试里的 `println!` 输出 | `-- --nocapture` | `nocapture` | [ch11 §11.2.2](ch11-testing.md)、[x05 §5](x05-debugging-and-performance.md) |
| 想跳过慢的测试 | `#[ignore]` | `ignore`、`--ignored` | [ch11 §11.2](ch11-testing.md) |
| 想写只在测试时编译的代码 | `#[cfg(test)]` | `cfg(test)`、`mod tests` | [ch11 §11.1](ch11-testing.md) |
| 想写集成测试 | `tests/` 目录 | `tests/`、集成测试 | [ch11](ch11-testing.md) |
| 想让文档里的示例也是测试 | 文档测试 | `doc test`、`///` | [ch14 文档注释](ch14-cargo-and-crates-io.md) |
| 想让发布版本更快或更小 | release profile | `profile`、`opt-level`、`lto` | [ch14 §14.1](ch14-cargo-and-crates-io.md) |
| 想让一个包的功能可选 | `[features]` | `features`、`cfg(feature)` | [ch14](ch14-cargo-and-crates-io.md) |
| 想让多个包共用一个 `Cargo.lock` | 工作空间 | `[workspace]`、`workspace` | [ch14](ch14-cargo-and-crates-io.md) |
| 想把深层路径整理成简单的公共 API | `pub use` | `pub use`、重导出 | [ch14](ch14-cargo-and-crates-io.md)、[ch07 §7.4](ch07-modules-and-packages.md) |
| 想把模块写进单独的文件 | `mod foo;` | `mod`、`foo.rs` | [ch07 §7.5](ch07-modules-and-packages.md) |
| 想升级某一个依赖 | `cargo update -p 包名` | `cargo update` | [x04 §12](x04-toolchain-and-workflow.md) |
| 想查为什么某个依赖被引入 | `cargo tree -i 包名` | `cargo tree`、`-i` | [x04 §12](x04-toolchain-and-workflow.md) |
| 想把代码从旧 edition 迁移到新的 | `cargo fix --edition` | `edition`、`cargo fix` | [x07 §一](x07-editions-and-new-features.md) |

## 8. 宏、unsafe 与 FFI

| 情境 | 功能名 | 关键词 | 见哪一节 |
| --- | --- | --- | --- |
| 想看宏展开以后的代码 | `cargo expand` | `cargo expand`、`-Zunpretty` | [ch20-macros §20.5.3](ch20-macros.md)、[x05 §6](x05-debugging-and-performance.md) |
| 想写递归的宏 | 递归与 tt-muncher | `tt`、递归 | [ch20-macros](ch20-macros.md) |
| 想让宏内部的辅助规则不被外部调用 | 内部规则 | `@`、内部规则 | [ch20-macros](ch20-macros.md) |
| 想让宏能在其他 crate 里用 | 导出宏 | `#[macro_export]`、`$crate` | [ch20-macros](ch20-macros.md) |
| 想写一个自动生成 trait 实现的宏 | 过程宏（派生宏） | `proc_macro_derive`、`syn`、`quote` | [ch20-macros](ch20-macros.md) |
| 想把 Rust 函数暴露给 C 或 Swift 调用 | `#[unsafe(no_mangle)] extern "C"` | `no_mangle`、`extern "C"` | [ch20 §20.1](ch20-advanced-features.md) |
| 想让结构体的内存布局和 C 一样 | `#[repr(C)]` | `repr(C)` | [ch20 §20.1](ch20-advanced-features.md) |
| 想把 C 字符串转成 Rust 字符串 | `CStr::from_ptr` | `CStr`、`CString` | [ch20 §20.1](ch20-advanced-features.md) |
| 想检查 unsafe 代码有没有未定义行为 | Miri | `miri`、UB | [x05 §7](x05-debugging-and-performance.md) |
| 想在 `unsafe` 里借用一个切片的两半 | `split_at_mut` | `split_at_mut` | [ch20 §20.1](ch20-advanced-features.md) |
| 想让一个全局变量可变 | `static` 配合原子类型、`Mutex`、`OnceLock` | `static`、`LazyLock` | [ch20 §20.5](ch20-advanced-features.md) |

## 9. 调试与性能

| 情境 | 功能名 | 关键词 | 见哪一节 |
| --- | --- | --- | --- |
| 想用调试器单步执行 | `rust-lldb` | `lldb`、断点 | [x05 §3](x05-debugging-and-performance.md) |
| 想看 `Vec`、`String` 在调试器里的内容 | lldb 的数据格式化 | `lldb`、`frame variable` | [x05 §3.4](x05-debugging-and-performance.md) |
| 想记录日志并按级别过滤 | `RUST_LOG`、`tracing` | `tracing`、`RUST_LOG`、`log` | [x05 §4](x05-debugging-and-performance.md) |
| 想找出谁在拖慢程序 | 火焰图、Instruments | `flamegraph`、`Instruments` | [x05 性能分析](x05-debugging-and-performance.md) |
| 想基准测试一段代码 | `criterion` | `criterion`、`black_box` | [x05 性能分析](x05-debugging-and-performance.md) |
| 想避免函数调用被优化掉 | `std::hint::black_box` | `black_box` | [x05 性能分析](x05-debugging-and-performance.md) |
| 想知道一个依赖拖大了二进制体积 | `cargo bloat` | `cargo bloat` | [x05 性能分析](x05-debugging-and-performance.md) |
| 想找出 `clone` 之类的多余开销 | clippy 的 `redundant_clone` | `clippy`、`redundant_clone` | [x04 §6](x04-toolchain-and-workflow.md) |

## 10. 工具链与项目设置

| 情境 | 功能名 | 关键词 | 见哪一节 |
| --- | --- | --- | --- |
| 想知道本机的 Rust 是从哪里装的，能不能用 rustup | Homebrew 与 rustup 的区别 | `rustup`、`brew` | [ch01 §1.1](ch01-getting-started.md)、[x04 §1](x04-toolchain-and-workflow.md) |
| 想固定项目使用的工具链版本 | `rust-toolchain.toml` | `rust-toolchain` | [x04 §3](x04-toolchain-and-workflow.md) |
| 想统一代码格式 | `rustfmt.toml`、`cargo fmt` | `rustfmt`、`fmt` | [x04 §5](x04-toolchain-and-workflow.md) |
| 想配置 clippy 的检查级别 | `[lints]` 表 | `clippy`、`lints` | [x04 §6](x04-toolchain-and-workflow.md) |
| 想查 crate 的文档和 API | docs.rs | `docs.rs`、`feature` 标记 | [x03](x03-community-crates.md) |
| 想知道某个语法是哪个版本才稳定的 | 版本特性总表 | `stable`、`1.88`、版本 | [x07 §三](x07-editions-and-new-features.md) |
| 想给项目设定最低支持的 Rust 版本 | `rust-version`（MSRV） | `rust-version`、MSRV | [x07](x07-editions-and-new-features.md) |
| 想让 `Cargo.lock` 不进 git | git 忽略策略 | `Cargo.lock`、`.gitignore` | [x04 §8](x04-toolchain-and-workflow.md) |
| 想在提交前自动检查 | pre-commit 钩子 | `pre-commit` | [x04 §10](x04-toolchain-and-workflow.md) |
