# 第 11 章 自动化测试（Writing Automated Tests）

> 对应官方：[ch11-00 Writing Automated Tests](https://doc.rust-lang.org/book/ch11-00-testing.html) · [11.1 How to Write Tests](https://doc.rust-lang.org/book/ch11-01-writing-tests.html) · [11.2 Controlling How Tests Are Run](https://doc.rust-lang.org/book/ch11-02-running-tests.html) · [11.3 Test Organization](https://doc.rust-lang.org/book/ch11-03-test-organization.html)
>
> 配套演示：
> - `cargo test -p lab --bin c11_test_basics`（断言全家桶 + `should_panic` + `Result` + `#[ignore]`）
> - `cargo test -p lab --bin c11_test_fixtures`（RAII 夹具、临时目录、参数化、并行与共享状态）
> - `cargo test -p lab --bin c11_test_control -- --nocapture`（并行/串行、过滤、输出）
> - `cargo test -p lab --bin c11_mock_trait`（用 trait 手写 mock）
> - `cargo test -p lab-ext --bin e11_proptest`（属性测试）
> - `cargo test -p lab --bin p03_minigrep`（第 12 章项目里的单元测试）
>
> 难度：入门 → 进阶 · 阅读时间：约 60 分钟

测试在 Rust 里不是“外挂”：编译器、cargo、rustdoc 三者联手，把 `#[test]`、`tests/` 目录、文档里的示例代码都变成可以一条命令跑完的测试。不需要装 JUnit、XCTest、pytest，也不需要配置文件。

## 本章你会学到

- 怎么写一个测试函数（`#[test]`），`cargo test` 做了什么
- `assert!` / `assert_eq!` / `assert_ne!` / `matches!` / 自定义失败信息
- 怎么测“应该 panic”（`#[should_panic]`），怎么在测试里用 `?`（返回 `Result`）
- 控制测试怎么跑：并行 / 串行、看输出、按名字过滤、`#[ignore]`
- 单元测试、集成测试、**文档测试**三种测试放哪、怎么跑
- 测私有函数、`tests/common/mod.rs` 共享代码、二进制 crate 怎么做集成测试
- 官方没细讲但天天用到的：夹具（setup / teardown）、参数化测试、浮点比较、并行带来的共享状态问题、临时目录、手写 mock、属性测试（proptest）、nextest、覆盖率、快照测试、基准测试

## 11.1 如何编写测试（How to Write Tests）

### 11.1.1 测试函数的剖析（The Anatomy of a Test Function）

一个测试就是一个带 `#[test]` 属性（attribute）的普通函数：无参数、无返回值（或返回 `Result`），函数体里 **panic = 失败，正常返回 = 通过**。

> 🧠 对比：Swift 的 XCTest 要继承 `XCTestCase`，方法名以 `test` 开头，靠 `XCTAssert*` 报告失败；JUnit 用 `@Test` 加断言。Rust 最像 JUnit 的注解风格，但没有测试类，也没有 `setUp`/`tearDown` 钩子——一切都是普通函数。

新建一个库 crate 就自带一个示例测试：

```bash
cargo new adder --lib
```

`src/lib.rs` 里 cargo 替你写好了：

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

三个要点：

1. `#[cfg(test)]`：这个模块**只在 `cargo test` 时编译**，正式产物里没有它（见 11.3）。
2. `use super::*;`：`tests` 是子模块，默认看不到父模块的名字，要把它们引进来。
3. `#[test]`：告诉编译器“这是个测试”。同一个模块里也可以放不带 `#[test]` 的辅助函数。

运行：

```bash
cargo test
```

```text
   Compiling adder v0.1.0 (/path/to/adder)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.22s
     Running unittests src/lib.rs (target/debug/deps/adder-5c29ee8aad2dc926)

running 1 test
test tests::it_works ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests adder

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

读这段输出：

- `Running unittests src/lib.rs`：这是**单元测试**那一批（源码里 `#[cfg(test)]` 的测试）。
- `test tests::it_works ... ok`：测试名是**模块路径 + 函数名**。
- `0 measured`：基准测试（benchmark）的数量，稳定版里基本永远是 0（见 11.7）。
- `0 filtered out`：被命令行过滤掉的测试数（11.2）。
- 最后的 `Doc-tests adder`：**文档测试**那一批，目前没有（见 11.4）。

> 💡 小知识：`cargo test` 其实是“先用测试模式（`--test`）编译一个**专门的测试二进制**，再运行它”。这个二进制的 `main` 是编译器自动生成的：收集所有 `#[test]` 函数、起线程跑、统计汇总。所以你在 `src/main.rs` 里写的 `main` 在测试时**根本不会被调用**。

> 🔍 想不起名字时：测试框架叫 **libtest**；`cargo test -- --help` 看到的选项都是它的。`--` 之前的参数给 cargo，之后的给 libtest。

#### 失败长什么样

再加一个必然失败的测试：

```rust
#[cfg(test)]
mod tests {
    #[test]
    fn exploration() {
        assert_eq!(2 + 2, 4);
    }

    #[test]
    fn another() {
        panic!("Make this test fail");
    }
}
```

`cargo test` 会把每个失败测试的输出（含 panic 信息、位置）集中列在 `failures:` 下面：

```text
running 2 tests
test tests::another ... FAILED
test tests::exploration ... ok

failures:

---- tests::another stdout ----

thread 'tests::another' (2038500) panicked at src/lib.rs:10:9:
Make this test fail
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    tests::another

test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

error: test failed, to rerun pass `--lib`
```

最后一行很实用：它告诉你只重跑这一批要用什么参数（这里是 `--lib`，集成测试时会变成 `--test xxx`）。

> ⚠️ 坑：测试线程 panic 只算**这一个测试**失败，不会拖垮其它测试，但**一次 `cargo test` 里若某一批（比如 lib 单元测试）失败，后面几批（集成测试、文档测试）默认不再运行**。想一次看全部失败用 `cargo test --no-fail-fast`。

### 11.1.2 用 assert! 检查结果（Checking Results with the assert! Macro）

`assert!(表达式)`：表达式为 `true` 通过，为 `false` 就 `panic!`。官方的例子：矩形能不能装下另一个矩形。

```rust
#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    fn can_hold(&self, other: &Rectangle) -> bool {
        self.width > other.width && self.height > other.height
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn larger_can_hold_smaller() {
        let larger = Rectangle { width: 8, height: 7 };
        let smaller = Rectangle { width: 5, height: 1 };

        assert!(larger.can_hold(&smaller));
    }

    #[test]
    fn smaller_cannot_hold_larger() {
        let larger = Rectangle { width: 8, height: 7 };
        let smaller = Rectangle { width: 5, height: 1 };

        assert!(!smaller.can_hold(&larger)); // 想断言 false：加一个 !
    }
}
```

> 💡 小知识：`debug_assert!` / `debug_assert_eq!` / `debug_assert_ne!` 是同一家族，但**只在 debug 构建里生效**（release 里整句被去掉）。它们用在**正式代码**里做“开发期自检”，不是测试专用。
>
> 🧠 对比：Swift 的 `assert(_:)` 同样只在 debug 构建生效，`precondition` 才在 release 里也检查。Rust 里对应的是 `debug_assert!`（≈ Swift `assert`）和 `assert!`（≈ `precondition`，总是检查）。

### 11.1.3 用 assert_eq! 和 assert_ne! 测试相等（Testing Equality）

比“`assert!(a == b)`”更好：失败时会把**两边的值**都打印出来。

```rust
pub fn add_two(a: u64) -> u64 {
    a + 2
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_adds_two() {
        let result = add_two(2);
        assert_eq!(result, 4);
        assert_ne!(result, 5); // 不相等才通过
    }
}
```

把 `add_two` 的实现故意写错（`a + 3`），或者断言写成 `assert_eq!(add_two(2), 5)`，失败输出是：

```text
---- tests::eq_fails stdout ----

thread 'tests::eq_fails' (1905381) panicked at src/lib.rs:55:9:
assertion `left == right` failed
  left: 4
 right: 5
```

要点：

- 参数位置叫 `left` / `right`，Rust **不规定哪边是“期望值”**（JUnit 是 `assertEquals(expected, actual)`，Rust 里 `assert_eq!(actual, expected)` 和反过来都常见，团队内保持一致即可）。
- 被比较的类型必须实现 `PartialEq`（比较）和 `Debug`（打印）。自己的 struct/enum 一般 `#[derive(PartialEq, Debug)]` 就行，忘了加会得到 E0369 或 E0277（见“常见编译错误”）。
- 两边类型可以不同，只要 `左 == 右` 能编译：`assert_eq!(String::from("a"), "a")` 可以（`String: PartialEq<&str>`）。

> 🛠️ 社区实践：`assert_eq!` 对大结构体、长字符串的 diff 显示很难读。社区常用 [`pretty_assertions`](https://crates.io/crates/pretty_assertions)：在测试模块里 `use pretty_assertions::assert_eq;`，失败时输出彩色逐行 diff，代码不用改。

### 11.1.4 添加自定义失败信息（Adding Custom Failure Messages）

`assert!`、`assert_eq!`、`assert_ne!` 都接受**额外的格式化参数**，写法和 `format!` 完全一样：

```rust
pub fn greeting(name: &str) -> String {
    format!("Hello {name}!")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn greeting_contains_name() {
        let result = greeting("Carol");
        assert!(
            result.contains("Carol"),
            "Greeting did not contain name, value was `{result}`"
        );
    }
}
```

位置规则：`assert!` 第 1 个参数之后、`assert_eq!`/`assert_ne!` 前两个参数之后，剩下的都是 `format!` 参数。

> 💡 小知识：循环里做断言时，把**循环变量**写进信息：`assert_eq!(f(x), y, "x = {x}")`。否则失败时你只知道“有一行错了”，不知道是哪一行。

### 11.1.5 用 should_panic 检查 panic（Checking for Panics with should_panic）

有些函数的“契约”就是：参数不合法时 panic。测试这个契约：加 `#[should_panic]`，**panic 了才算通过**。

```rust
pub struct Guess {
    value: i32,
}

impl Guess {
    pub fn new(value: i32) -> Guess {
        if value < 1 || value > 100 {
            panic!("Guess value must be between 1 and 100, got {value}.");
        }

        Guess { value }
    }

    pub fn value(&self) -> i32 {
        self.value
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[should_panic]
    fn greater_than_100() {
        Guess::new(200);
    }
}
```

问题：只写 `#[should_panic]`，**任何原因的 panic 都算通过**——比如 `Guess::new` 里有个别的 bug 触发 `unwrap()` 失败，测试照样绿。所以要加 `expected`，值是 panic 信息里必须包含的**子串**：

```rust
pub struct Guess {
    value: i32,
}

impl Guess {
    pub fn new(value: i32) -> Guess {
        if value < 1 {
            panic!("Guess value must be greater than or equal to 1, got {value}.");
        } else if value > 100 {
            panic!("Guess value must be less than or equal to 100, got {value}.");
        }

        Guess { value }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[should_panic(expected = "less than or equal to 100")]
    fn greater_than_100() {
        Guess::new(200);
    }
}
```

如果 panic 信息对不上，或者根本没 panic，输出分别是（真实输出）：

```text
---- tests::wrong_message stdout ----

thread 'tests::wrong_message' (1905386) panicked at src/lib.rs:24:13:
Guess value must be between 1 and 100, got 200.
note: panic did not contain expected string
      panic message: "Guess value must be between 1 and 100, got 200."
 expected substring: "less than or equal to 100"

---- tests::no_panic stdout ----
note: test did not panic as expected at src/lib.rs:66:8
```

> ⚠️ 坑：`#[should_panic]` 的测试函数**必须返回 `()`**。写成 `-> Result<..>` 会得到编译错误：`functions using #[should_panic] must return ()`。
>
> ⚠️ 坑：`should_panic` 只能抓“同线程里的 panic”。如果代码在另一个线程里 panic，要先 `join().unwrap()` 把它传回来。
>
> 🛠️ 社区实践：想对返回值做更精细的断言，比如“这个调用应该返回某种 `Err`”，别靠 `should_panic`，直接 `assert!(matches!(r, Err(MyError::Parse(_))))`，更清晰也更稳（见 11.6.3）。

### 11.1.6 在测试中使用 Result<T, E>（Using Result<T, E> in Tests）

测试函数可以返回 `Result<(), E>`：返回 `Ok(())` 通过，返回 `Err(..)` 失败。好处是可以在测试里用 `?`，不用到处 `.unwrap()`。

```rust
pub fn add(left: u64, right: u64) -> u64 {
    left + right
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() -> Result<(), String> {
        let result = add(2, 2);

        if result == 4 {
            Ok(())
        } else {
            Err(String::from("two plus two does not equal four"))
        }
    }
}
```

更常见的写法是 `Result<(), Box<dyn std::error::Error>>`，这样任何实现了 `Error` 的错误都能被 `?` 自动装箱：

```rust
use std::error::Error;

fn parse_pair(s: &str) -> Result<(i32, i32), std::num::ParseIntError> {
    let (a, b) = s.split_once(',').unwrap_or((s, "0"));
    Ok((a.trim().parse()?, b.trim().parse()?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_pair() -> Result<(), Box<dyn Error>> {
        let (a, b) = parse_pair("3, 4")?; // 解析失败 -> 测试失败，并打印 Err 的 Debug
        assert_eq!((a, b), (3, 4));
        Ok(())
    }
}
```

> ⚠️ 坑：不能对返回 `Result` 的测试加 `#[should_panic]`。想断言“某个操作返回 `Err`”，直接对结果断言：`assert!(op().is_err())`，**不要**用 `?`（那样 `Err` 会让测试失败而不是通过）。
>
> 💡 小知识：`fn main() -> Result<(), Box<dyn Error>>` 与测试返回 `Result` 背后是同一个 trait：`std::process::Termination`。这解释了为什么 `Result<(), E>` 在两个地方都能当返回值。

> 🔍 想不起名字时：这几个断言宏都在 `std` 里，不需要 `use`：`assert!`、`assert_eq!`、`assert_ne!`、`debug_assert!` 系列、`matches!`、`unreachable!`、`todo!`、`unimplemented!`。

## 11.2 控制测试如何运行（Controlling How Tests Are Run）

`cargo test` 的参数分两段：

```bash
cargo test <给 cargo 的参数> -- <给测试二进制 (libtest) 的参数>
```

- `cargo test --help` 看前半段（`-p`、`--lib`、`--test`、`--release`…）
- `cargo test -- --help` 看后半段（`--test-threads`、`--nocapture`、`--ignored`…）

下面的演示全部来自 `lab/src/bin/c11_test_control.rs`：4 个各睡 300ms 的 `slow_*` 测试，外加 `math::` / `text::` 两个小模块，一个 `#[ignore]` 测试。

### 11.2.1 并行或串行运行测试（Running Tests in Parallel or Consecutively）

默认情况下，libtest **每个测试起一个线程，并行跑**（线程数默认等于 CPU 核数）。真实输出：

```text
$ cargo test -p lab --bin c11_test_control
running 8 tests
test tests::needs_special_environment ... ignored, 需要手动开启：--ignored
test tests::math::add_small ... ok
test tests::math::mul_small ... ok
test tests::text::shout_adds_bang ... ok
test tests::slow_b ... ok
test tests::slow_d ... ok
test tests::slow_a ... ok
test tests::slow_c ... ok

test result: ok. 7 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.31s
```

注意两点：顺序**不固定**（`slow_b` 先于 `slow_a`），总耗时 0.31s ≈ 一个 slow 的耗时。

改成单线程：

```bash
cargo test -- --test-threads=1
```

```text
running 8 tests
test tests::math::add_small ... ok
test tests::math::mul_small ... ok
test tests::needs_special_environment ... ignored, 需要手动开启：--ignored
test tests::slow_a ... ok
test tests::slow_b ... ok
test tests::slow_c ... ok
test tests::slow_d ... ok
test tests::text::shout_adds_bang ... ok

test result: ok. 7 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 1.21s
```

顺序变成了字母序，耗时 1.21s ≈ 四个之和。

什么时候要用 `--test-threads=1`？

- 测试之间**共享了外部状态**：同一个文件、同一个端口、全局变量、环境变量、当前工作目录。
- 想让 `--nocapture` 的输出别交错（见下）。
- 调试时想要稳定的执行顺序。

> ⚠️ 坑：测试**代码里**依赖执行顺序是错误的。顺序可能在你换机器、换核数后变化。正确做法是让每个测试各自准备、各自清理（见 11.5 夹具与隔离），而不是靠 `--test-threads=1` 掩盖。
>
> 🧠 对比：XCTest 默认**串行**，要用 `-parallel-testing-enabled YES` 才并行；Rust 反过来，默认并行，所以“测试线程安全”是你要主动考虑的事。
>
> 💡 小知识：环境变量 `RUST_TEST_THREADS=1` 与 `--test-threads=1` 等价，写在 CI 配置里很方便。

### 11.2.2 显示函数输出（Showing Function Output）

测试里的 `println!` / `print!` / `eprintln!` 输出默认被**捕获**：测试**通过**时丢弃，**失败**时才显示在那个测试的 `stdout` 段下面。

想一直看：

```bash
cargo test -- --nocapture                    # 不捕获，直接写到终端
cargo test -- --show-output                  # 仍然捕获，但通过的测试也在末尾汇总显示
```

`--nocapture` + 并行 = 输出交错在一起，所以常和 `--test-threads=1` 搭配。即使单线程，也有一个小别扭——`test xxx ...` 这一行先被打印，测试里的 `println!` 紧接着往同一行后面写（真实输出）：

```text
$ cargo test -- --nocapture --test-threads=1
running 8 tests
test tests::math::add_small ... [Some("tests::math::add_small")] add_small 开始
ok
test tests::math::mul_small ... ok
test tests::needs_special_environment ... ignored, 需要手动开启：--ignored
test tests::slow_a ... [Some("tests::slow_a")] slow_a 开始
[Some("tests::slow_a")] slow_a 结束
ok
```

`--show-output` 则是把通过的测试的输出，**统一**放在最后的 `successes:` 段里：

```text
$ cargo test -- --show-output math
running 2 tests
test tests::math::mul_small ... ok
test tests::math::add_small ... ok

successes:

---- tests::math::add_small stdout ----
[Some("tests::math::add_small")] add_small 开始


successes:
    tests::math::add_small
    tests::math::mul_small

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 6 filtered out; finished in 0.00s
```

> 💡 小知识：上面输出里 `[Some("tests::math::add_small")]` 是 `thread::current().name()` 的结果，说明 libtest 用**测试名当线程名**。这就是失败信息里 `thread 'tests::another' panicked at ...` 的来源。
>
> ⚠️ 坑：捕获只针对 `println!` 这类**经过 Rust 标准库**的输出。你自己调 C 库 `printf` 或子进程直接写 fd 1 的输出不会被捕获，会直接冲到终端。
>
> 🛠️ 社区实践：想在失败时看到更多上下文，别在测试里满屏 `println!`，而是把状态放进断言信息里（11.1.4），或用 `dbg!`。

### 11.2.3 按名称运行部分测试（Running a Subset of Tests by Name）

`cargo test <过滤串>`：测试**全路径名包含**这个子串的才会运行。

#### 运行单个测试

给完整的名字（或唯一的片段）。加 `-- --exact` 则要求**全路径完全相等**：

```bash
cargo test one_hundred
cargo test tests::math::add_small -- --exact
```

```text
running 1 test
test tests::math::add_small ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 7 filtered out; finished in 0.00s
```

> ⚠️ 坑：`--exact` 要写**完整路径**（含模块 `tests::math::`）。只写 `math::add_small --exact` 得到 `running 0 tests`，我在演示里验证过。

> ⚠️ 坑：`cargo test` 自己**只接受一个**过滤串。`cargo test add_two internal` 会直接报 `error: unexpected argument 'internal' found`（真实输出）。要同时给多个过滤串，把它们放到 `--` 后面交给 libtest：`cargo test -- add_small shout`，满足**任一**即运行（我在演示里验证过，匹配到 2 个测试）。

#### 过滤运行多个测试

过滤串是**子串匹配**，模块名也算在名字里，所以 `cargo test math` 一次跑 `math::` 下所有测试；`cargo test add` 会匹配所有名字含 `add` 的（真实输出，来自沙箱 crate，它同时有单元测试和集成测试）：

```text
$ cargo test add
     Running unittests src/lib.rs (target/debug/deps/adder2-bb0f0e291323f42d)

running 2 tests
test tests::add_three_and_two ... ok
test tests::add_two_and_two ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.00s

     Running tests/another_test.rs (target/debug/deps/another_test-4f29e49dfa1270d9)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 1 filtered out; finished in 0.00s

     Running tests/integration_test.rs (target/debug/deps/integration_test-166d5396caa7c308)

running 1 test
test it_adds_two ... ok
```

反向——**跳过**名字含某串的：

```bash
cargo test -- --skip slow      # 可重复：--skip a --skip b
```

```text
running 4 tests
test tests::needs_special_environment ... ignored, 需要手动开启：--ignored
test tests::math::mul_small ... ok
test tests::math::add_small ... ok
test tests::text::shout_adds_bang ... ok

test result: ok. 3 passed; 0 failed; 1 ignored; 0 measured; 4 filtered out; finished in 0.00s
```

只想看有哪些测试而不跑：

```bash
cargo test -- --list
```

```text
tests::math::add_small: test
tests::math::mul_small: test
tests::needs_special_environment: test
tests::slow_a: test
tests::slow_b: test
tests::slow_c: test
tests::slow_d: test
tests::text::shout_adds_bang: test

8 tests, 0 benchmarks
```

### 11.2.4 除非特别指定，否则忽略某些测试（Ignoring Some Tests Unless Specifically Requested）

耗时很长、需要外部环境（数据库、网络、GPU）的测试，加 `#[ignore]`，日常 `cargo test` 就会跳过：

```rust
#[test]
fn it_works() {
    assert_eq!(2 + 2, 4);
}

#[test]
#[ignore = "要连数据库，日常不跑"] // 可以带一句原因，会显示在输出里
fn expensive_test() {
    // 假装这里要跑一个小时
}
```

```text
test tests::expensive_test ... ignored
```

（带原因时显示成 `ignored, 要连数据库，日常不跑`，参见上面的输出。）

三种运行方式：

| 命令 | 效果 |
|---|---|
| `cargo test` | 不跑 ignored 的 |
| `cargo test -- --ignored` | **只**跑 ignored 的 |
| `cargo test -- --include-ignored` | 全跑（ignored 的 + 普通的） |

真实输出（沙箱 crate，`cargo test -- --ignored`）：

```text
running 1 test
test tests::expensive_test ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 4 filtered out; finished in 0.00s
```

> 🛠️ 社区实践：CI 常见分两档——PR 上跑 `cargo test`（快），夜间任务跑 `cargo test -- --include-ignored`（慢测试、集成测试）。也可以用 Cargo feature 或环境变量去控制，但 `#[ignore]` 最简单直接。
>
> 💡 小知识：`#[ignore]` 的测试**仍然会被编译**，所以它们不会悄悄烂掉成编译错误。

### 11.2.5 其它常用开关（官方书里没列全的）

| 选项 | 作用 |
|---|---|
| `cargo test --no-run` | 只编译不运行（会打印测试二进制路径） |
| `cargo test --release` | 用优化构建跑测试（性能敏感、或要复现 release-only 溢出行为） |
| `cargo test -- --test-threads=N` | 并行度 |
| `cargo test -- --nocapture` / `--show-output` | 输出控制，见 11.2.2 |
| `cargo test --no-fail-fast` | 某批失败后仍继续跑别的批次 |
| `cargo test -- --exact name` | 全名精确匹配 |
| `cargo test -- --skip pat` | 跳过 |
| `cargo test -- --format terse` (`-q`) | 一个测试一个字符 `.`，适合很多测试时 |
| `cargo test -- --report-time` / `--shuffle` | 需要 nightly 才能用（`-Z unstable-options`）[未验证稳定性] |
| `RUST_BACKTRACE=1 cargo test` | 失败时带 backtrace |
| `cargo test -- --nocapture` + `RUST_LOG=debug` | 配合 `tracing`/`env_logger` 看日志 |

## 11.3 测试的组织结构（Test Organization）

Rust 社区把测试分成三类，各有各的位置：

| 类别 | 放哪里 | 能访问什么 | 编译成什么 |
|---|---|---|---|
| 单元测试（unit tests） | 被测代码**同一个文件**，`#[cfg(test)] mod tests` | 私有的、公开的都能测 | 和库/二进制**一起**编成一个测试二进制 |
| 集成测试（integration tests） | crate 根目录下的 `tests/` | 只能用 crate 的**公开 API**（像外部用户一样） | `tests/` 下**每个 .rs 文件**是一个独立 crate |
| 文档测试（doc tests） | `///` / `//!` 里的代码块 | 只能用公开 API | 每个代码块单独编译（见 11.4） |

### 11.3.1 单元测试（Unit Tests）

目的：把一小段代码**隔离**起来，验证它自己对不对。惯例是每个文件底部放一个 `tests` 模块。

#### tests 模块与 #[cfg(test)]

`#[cfg(test)]` 是**条件编译**：只有 `cargo test` 才会编译这个模块。好处：

- 正式构建更快、产物更小（测试代码、测试依赖都不进 release）。
- 单元测试里可以放辅助函数、`dev-dependencies` 的 `use`，不污染正式代码。

> 🧠 对比：iOS 里测试在独立的 Test Target，通过 `@testable import` 才能访问 internal 成员。Rust 把测试直接塞进被测文件，靠“子模块能看到父模块私有项”这条语言规则就能访问私有内容。
>
> 💡 小知识：`#[cfg(test)]` 只对**这个 crate 自己的**测试起作用。集成测试（`tests/` 里的文件）把你的库当成普通的外部依赖来编译，库里的 `#[cfg(test)]` 代码在那时**不存在**。所以不能从集成测试里用单元测试里的辅助函数。

#### 测试私有函数（Testing Private Functions）

社区里有“要不要测私有函数”的争论；Rust 的态度是：**随便你**，语言允许。因为子模块能访问祖先模块的私有项：

```rust
pub fn add_two(a: u64) -> u64 {
    internal_adder(a, 2)
}

fn internal_adder(left: u64, right: u64) -> u64 {
    left + right
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn internal() {
        assert_eq!(internal_adder(2, 2), 4); // internal_adder 是私有的，照样能测
    }
}
```

> 🛠️ 社区实践：多数项目的做法是**优先通过公开函数测行为**，只在私有函数里有复杂逻辑（解析、算法）时才为它写单独的单元测试。测私有函数把测试和实现细节绑死，重构时测试会跟着碎。

### 11.3.2 集成测试（Integration Tests）

集成测试验证“多个部分一起工作”，并且**只能走公开 API**——和你的库的真实用户处境一样。

#### tests 目录（The tests Directory）

在项目根目录（和 `src` 同级）建 `tests/`，cargo 会自动识别：

```text
adder/
├── Cargo.toml
├── src/
│   └── lib.rs
└── tests/
    ├── integration_test.rs
    └── another_test.rs
```

`tests/integration_test.rs`：

```rust,ignore
use adder::add_two; // 像外部 crate 一样 use（这里 adder 是 crate 名）

#[test]
fn it_adds_two() {
    let result = add_two(2);
    assert_eq!(result, 4);
}
```

注意：

- **不需要** `#[cfg(test)]`，`tests/` 目录本来就只在 `cargo test` 时编译。
- 每个 `tests/*.rs` 文件被编成一个**独立的 crate**，各自有一行 `Running tests/xxx.rs`。
- 需要 `use adder::...`，因为它是外部 crate。

完整的 `cargo test`（真实输出，`adder2` 是我在沙箱里做的实验 crate，它有 5 个单元测试、2 个集成测试文件、1 个文档测试）：

```text
     Running unittests src/lib.rs (target/debug/deps/adder2-bb0f0e291323f42d)

running 5 tests
test tests::expensive_test ... ignored
test tests::add_two_and_two ... ok
test tests::internal ... ok
test tests::add_three_and_two ... ok
test tests::one_hundred ... ok

test result: ok. 4 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/another_test.rs (target/debug/deps/another_test-4f29e49dfa1270d9)

running 1 test
test also_works ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/integration_test.rs (target/debug/deps/integration_test-166d5396caa7c308)

running 1 test
test it_adds_two ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests adder2

running 1 test
test src/lib.rs - add_two (line 5) ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

一次 `cargo test` 依次跑四类：单元测试 → 每个集成测试文件 → 文档测试。**前面一类失败，后面的默认不跑**（`--no-fail-fast` 可以全跑）。

只跑某个集成测试文件：

```bash
cargo test --test integration_test
```

```text
     Running tests/integration_test.rs (target/debug/deps/integration_test-166d5396caa7c308)

running 1 test
test it_adds_two ... ok
```

其它常用的“选哪一批”开关：

| 命令 | 跑哪些 |
|---|---|
| `cargo test --lib` | 只跑库的单元测试 |
| `cargo test --bins` / `--bin <name>` | 只跑 bin 目标的单元测试 |
| `cargo test --test <name>` | 只跑 `tests/<name>.rs` |
| `cargo test --tests` | 所有单元测试 + 所有集成测试（**不含**文档测试） |
| `cargo test --doc` | 只跑文档测试 |
| `cargo test -p <pkg>` | 工作区里只测某个 package |
| `cargo test --workspace` | 工作区里所有 package |
| `cargo test --no-run` | 只编译测试，不运行（CI 里预热缓存、检查测试能编译） |
| `cargo test --no-fail-fast` | 某一批失败也继续跑其它批 |

#### 集成测试中的子模块（Submodules in Integration Tests）

多个集成测试文件常常要共用 setup 代码。很自然地会建 `tests/common.rs`，但这样 cargo 会把它**也当成一个测试文件**，在输出里多出一段 `Running tests/common.rs`，里面 `running 0 tests`——没用。

解决：用**旧式模块文件**路径 `tests/common/mod.rs`。cargo 不会把子目录里的文件当成测试 crate：

```text
├── tests
│   ├── common
│   │   └── mod.rs
│   └── integration_test.rs
```

`tests/common/mod.rs`：

```rust
pub fn setup() {
    // 这里放你的测试专用准备代码
}
```

`tests/integration_test.rs`：

```rust,ignore
use adder::add_two;

mod common; // 以后每个想用的测试文件都写这一行

#[test]
fn it_adds_two() {
    common::setup();

    let result = add_two(2);
    assert_eq!(result, 4);
}
```

> ⚠️ 坑：`tests/common/mod.rs` 里的函数只要有一个测试文件没用到它，那个文件编译时就会冒出 `dead_code` 警告，因为每个测试文件是独立的 crate。办法：在 `mod.rs` 顶部加 `#![allow(dead_code)]`。
>
> 💡 小知识：如果有很多集成测试文件，每个文件都是单独的二进制，链接开销叠加，`cargo test` 会明显变慢。社区做法是只留**一个** `tests/it/main.rs`，在里面 `mod a; mod b;`，把所有集成测试编成一个二进制（rust-analyzer 项目就是这么干的）。这样 `common` 也不需要 `mod.rs` 技巧，直接 `mod common;` 即可。

### 11.3.3 二进制 crate 的集成测试（Integration Tests for Binary Crates）

只有 `src/main.rs`、没有 `src/lib.rs` 的 crate，`tests/` 里**没法 `use` 它的函数**，因为二进制 crate 不导出任何东西。真实的报错：

```text
error[E0432]: unresolved import `bincrate`
 --> tests/t.rs:1:5
  |
1 | use bincrate::add;
  |     ^^^^^^^^ use of unresolved module or unlinked crate `bincrate`
  |
  = help: you might be missing a crate named `bincrate`
```

官方的建议（也是第 12 章 minigrep 的做法）：**`main.rs` 只放“胶水”，逻辑放进 `lib.rs`**。

```text
src/main.rs   ← 薄薄几行：解析参数、调用 lib、把错误打印到 stderr、设置退出码
src/lib.rs    ← 所有可测的逻辑
tests/        ← 通过 lib 的公开 API 做集成测试
```

（下面两段 `tests/` 里的代码依赖 cargo 创建的外部 crate 环境，所以标成 `ignore`；它们在 `/tmp` 沙箱里 `cargo test` 实测通过。）

如果确实想**把二进制当黑盒**测（传参数、看 stdout 和退出码），cargo 在编译集成测试时设置了环境变量 `CARGO_BIN_EXE_<bin 名>`，值是已编译好的可执行文件路径：

```rust,ignore
use std::process::Command;

#[test]
fn prints_sum() {
    // 编译期由 cargo 设置的环境变量，指向 target/debug/<bin 名>
    let exe = env!("CARGO_BIN_EXE_bincrate");
    let out = Command::new(exe).output().unwrap();
    assert!(out.status.success());
    assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), "3");
}
```

> 🛠️ 社区实践：黑盒测命令行程序，社区用 [`assert_cmd`](https://crates.io/crates/assert_cmd)（链式断言 stdout/stderr/退出码）+ [`predicates`](https://crates.io/crates/predicates) + [`assert_fs`](https://crates.io/crates/assert_fs)（临时文件夹）。ripgrep、fd 这类 CLI 工具大都这么测。

> 🔍 想不起名字时：`tests/` 目录的官方名字是 **integration tests**；cargo 的 target 类型叫 `[[test]]`；想关掉自动发现、手工指定入口，在 `Cargo.toml` 里写 `[[test]] name = "xxx" path = "..."`，`harness = false` 则让这个测试文件**自己提供 `main`**（用于自定义测试框架）。

## 11.4 文档测试（Doc Tests）

> 官方书在 ch14.2 讲文档注释时才顺带提到；但它本质上是第三种测试，放在这里一起讲。

写在 `///`（给下一个条目）或 `//!`（给所在模块/crate）里的 **Markdown 代码块，默认就是测试**。`cargo test` 会把每个代码块单独编译、运行。好处：文档里的示例**永远不会过期**。

我在沙箱里用 `rustdoc --test` 实际跑了一个小 crate（`docdemo`），源码如下：

```rust
//! 文档测试演示 crate。
//!
//! ```
//! let x = docdemo::double(21);
//! assert_eq!(x, 42);
//! ```

/// 乘 2。
///
/// ```
/// # // 以 `# ` 开头的行会参与编译，但不显示在文档里
/// # use docdemo::double;
/// assert_eq!(double(4), 8);
/// ```
pub fn double(x: i32) -> i32 {
    x * 2
}

/// 会 panic。
///
/// ```should_panic
/// docdemo::boom();
/// ```
pub fn boom() {
    panic!("boom");
}

/// 只编译不运行（例如会连网、会无限循环）。
///
/// ```no_run
/// docdemo::forever();
/// ```
pub fn forever() {
    loop {}
}

/// 跳过。
///
/// ```ignore
/// this is not even valid rust
/// ```
pub fn skipped() {}

/// 预期编译失败。
///
/// ```compile_fail
/// let x: i32 = "not a number";
/// ```
pub fn compile_fail_doc() {}
```

输出（5 个代码块，其中 1 个 `ignore`）：

```text
running 4 tests
test src/lib.rs - forever (line 30) - compile ... ok
test src/lib.rs - (line 3) ... ok
test src/lib.rs - boom (line 21) - should panic ... ok
test src/lib.rs - double (line 10) ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s

running 2 tests
test src/lib.rs - skipped (line 39) ... ignored
test src/lib.rs - compile_fail_doc (line 46) - compile fail ... ok

test result: ok. 1 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.04s
```

注意：

- 测试名里带**行号**，失败时能直接定位到文档里那个代码块。
- `forever` 显示 `- compile`：`no_run` 的代码只编译、不运行。
- 编译失败的块、should_panic 的块各自有后缀标记。

### 代码块属性速查

写在 ` ``` ` 后面，可用逗号组合（`rust,no_run`）：

| 属性 | 含义 |
|---|---|
| （无）或 `rust` | 编译并运行，panic 即失败 |
| `no_run` | 只编译，不运行（连网、死循环、需要真实文件的示例） |
| `ignore` | 不编译不运行（输出里计为 ignored，应当极少用） |
| `should_panic` | 运行后必须 panic |
| `compile_fail` | 必须**编译失败**（演示“这样写不行”），可加错误码 `compile_fail,E0499`（本手册大量使用） |
| `edition2018` / `edition2021` / `edition2024` | 指定这个块用哪个 edition 编译 |
| `text` | 不是 Rust，别当代码测（输出、命令行、伪代码） |
| `standalone_crate` | edition 2024 起文档测试会**合并**编译以提速，这个属性让某个块独立编译 |

> ⚠️ 坑：忘了给输出、shell 命令的代码块写 `text`/`bash`，它会被当成 Rust 去编译，然后文档测试莫名其妙失败。

### 隐藏行（Hidden Lines）

以 `# `（井号 + 空格）开头的行**参与编译，但不显示在渲染后的文档里**。用来隐藏 `use`、setup、`fn main`：

```rust
/// 把 `x` 加一。
///
/// ```
/// # use std::collections::HashMap; // 隐藏：读者不需要看到这行
/// # let mut m = HashMap::new();
/// # m.insert("a", 1);
/// let v = m["a"] + 1;
/// assert_eq!(v, 2);
/// ```
pub fn demo() {}
```

> 💡 小知识：你正在读的这份手册**不用隐藏行**，因为读者是在看 Markdown 源码（隐藏行会让代码看起来不完整）。真实 crate 的文档里用隐藏行是正确的做法。
>
> 💡 小知识：doc test 的运行方式——把你的代码块包进 `fn main() { ... }`（如果里面没有 `fn main`），crate 本身以普通外部依赖的身份 `use`。所以文档测试**只能用公开 API**，和集成测试一样。如果示例里要用 `?`，在块的最后一行写 `# Ok::<(), Box<dyn std::error::Error>>(())`（一个隐藏行，让 `main` 返回 `Result`）。
>
> ⚠️ 坑：**文档测试只对库 crate 生效**。纯二进制 crate 里写 `cargo test --doc` 会报 `no library targets found`（我在沙箱里试过）。bin 里的 `///` 示例不会被测试。这又是“逻辑放进 lib.rs”的一个理由。

更多（`# Examples` / `# Panics` / `# Errors` / `# Safety` 约定、`cargo doc --open`、intra-doc 链接）见 [第 14 章](ch14-cargo-and-crates-io.md)。

## 11.5 官方没细讲、但天天要用的测试技巧

### 11.5.1 夹具：setup 与 teardown（Fixtures）

Rust 没有 `setUp()` / `tearDown()` 钩子，也没有测试基类。惯用做法：

- **setup**：写一个普通的辅助函数，返回测试要用的东西。
- **teardown**：靠 **RAII**——把清理逻辑写进 `Drop`。离开作用域（含 panic 展开）时自动运行。

```rust
use std::fs;
use std::path::{Path, PathBuf};

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(name: &str) -> TempDir {
        let path = std::env::temp_dir().join(format!("demo-{name}-{}", std::process::id()));
        fs::create_dir_all(&path).unwrap();
        TempDir { path }
    }
    fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path); // Drop 里别 panic
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_a_file() {
        let dir = TempDir::new("writes"); // setup
        let file = dir.path().join("a.txt");
        fs::write(&file, "hi").unwrap();
        assert_eq!(fs::read_to_string(&file).unwrap(), "hi");
    } // dir 在这里 drop，目录被删除——即使上面的断言失败也一样
}
```

完整版（含返回 `(TempDir, PathBuf)` 的 `setup()`、`should_panic` 下的清理验证）在 `lab/src/bin/c11_test_fixtures.rs`。我用 `--nocapture --test-threads=1` 跑过，`panic` 的那个测试照样打印了 `[fixture] 清理 ...`：

```text
thread 'tests::fixture_cleans_up_on_panic' panicked at lab/src/bin/c11_test_fixtures.rs:133:9:
故意失败
[fixture] 清理 /var/folders/.../T/rust-lab-panic-48033-0
```

> ⚠️ 坑：`let _ = TempDir::new(..)` 和 `let _dir = TempDir::new(..)` **不一样**。`_` 不绑定变量，值**立刻被 drop**，目录刚建就删了；`_dir` 有名字，活到作用域末尾。
>
> ⚠️ 坑：如果测试进程被 `abort`（比如 `panic = "abort"` 的 profile、`process::exit`、被 kill），`Drop` 不会运行，临时文件会残留。放在系统临时目录里就问题不大。

**只想全局初始化一次**（比如初始化日志）：用 `std::sync::Once` 或 `OnceLock`：

```rust
use std::sync::Once;

static INIT: Once = Once::new();

fn init_once() {
    INIT.call_once(|| {
        // 这里的代码在整个测试进程里只会运行一次，哪怕很多测试同时调用
        println!("全局初始化");
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a() {
        init_once();
    }

    #[test]
    fn b() {
        init_once();
    }
}
```

> 🛠️ 社区实践：[`rstest`](https://crates.io/crates/rstest) 提供 `#[fixture]` 注解，和 pytest 的 fixture 概念接近；[`test-context`](https://crates.io/crates/test-context) 提供带 setup/teardown 的 trait；真要做临时目录用 [`tempfile`](https://crates.io/crates/tempfile)（`tempfile::tempdir()` 返回的对象 drop 时自动删，且处理了重名、权限、跨平台）。

### 11.5.2 参数化测试（Table-driven / Parameterized Tests）

同一个逻辑要用 N 组数据测。三种写法，从简单到强大：

**写法 A：循环一张表。** 最简单，缺点是第一行失败后后面的行不再检查，所以要把输入写进断言信息：

```rust
fn describe_temp(c: i32) -> &'static str {
    match c {
        i32::MIN..=0 => "freezing",
        1..=15 => "cold",
        16..=25 => "mild",
        _ => "hot",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_driven_loop() {
        let table = [(-5, "freezing"), (0, "freezing"), (1, "cold"), (16, "mild"), (26, "hot")];
        for (input, expected) in table {
            assert_eq!(describe_temp(input), expected, "输入 = {input}");
        }
    }
}
```

**写法 B：`macro_rules!` 把表展开成多个独立 `#[test]`。** 每一行是单独的测试，失败时测试名就是线索，也能单独运行：

```rust
fn describe_temp(c: i32) -> &'static str {
    match c {
        i32::MIN..=0 => "freezing",
        1..=15 => "cold",
        16..=25 => "mild",
        _ => "hot",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
        mild_at_sixteen: 16 => "mild",
        hot_at_forty: 40 => "hot",
    }
}
```

运行 `cargo test -p lab --bin c11_test_fixtures` 时，这 5 个会作为 `tests::freezing_at_zero` 之类各自出现。

**写法 C：社区 crate。** [`rstest`](https://crates.io/crates/rstest)（`#[rstest] #[case(0, "freezing")]`）、[`test-case`](https://crates.io/crates/test-case)（`#[test_case(0 => "freezing")]`）。写起来最短，代价是多一个 dev-dependency 和宏展开后的报错稍难读 [未验证具体报错格式]。

> 🧠 对比：Swift Testing 的 `@Test(arguments: [...])`、JUnit 的 `@ParameterizedTest`、pytest 的 `@pytest.mark.parametrize` 就是这件事。

### 11.5.3 matches!：断言“长得像什么”

`matches!(表达式, 模式)` 返回 `bool`，可带 `if` 守卫。断言枚举变体、错误种类时比 `assert_eq!` 方便（不需要类型实现 `PartialEq`，也不用构造完整的值）：

```rust
#[derive(Debug)]
enum MyError {
    Parse(String),
    TooBig(u32),
}

fn check(n: u32) -> Result<u32, MyError> {
    if n > 100 {
        Err(MyError::TooBig(n))
    } else {
        Ok(n)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn error_kind() {
        assert!(matches!(check(500), Err(MyError::TooBig(_))));
        assert!(matches!(check(500), Err(MyError::TooBig(n)) if n > 100)); // 带守卫
        assert!(matches!(check(5), Ok(5)));
        let _ = MyError::Parse(String::new()); // 避免未使用警告
    }
}
```

> ⚠️ 坑：`assert!(matches!(..))` 失败时只会说 `assertion failed: matches!(...)`，看不到实际值。加一条消息：`assert!(matches!(r, Ok(_)), "实际是 {r:?}")`。

### 11.5.4 浮点数比较：不要用 ==

`0.1 + 0.2 != 0.3`。比较浮点要用**误差范围**：

```rust
fn approx_eq(a: f64, b: f64, eps: f64) -> bool {
    (a - b).abs() <= eps
}

fn main() {
    println!("{}", 0.1 + 0.2 == 0.3); // false
    println!("{}", approx_eq(0.1 + 0.2, 0.3, 1e-9)); // true
}
```

```text
false
true
```

`f64::EPSILON`（≈ 2.2e-16）是“**1.0 附近**两个相邻浮点数的间距”，直接拿它当容差只在数值接近 1 时合理。大数要用**相对误差**：

```rust
fn rel_eq(a: f64, b: f64, rel: f64) -> bool {
    (a - b).abs() <= rel * a.abs().max(b.abs())
}

fn main() {
    let (a, b) = (1.0e10_f64, 1.0e10 + 1e-5);
    println!("{}", (a - b).abs() < f64::EPSILON); // false：绝对 epsilon 对大数太苛刻
    println!("{}", rel_eq(a, b, 1e-12)); // true
}
```

```text
false
true
```

> 🛠️ 社区实践：[`approx`](https://crates.io/crates/approx) 提供 `assert_relative_eq!(a, b, epsilon = 1e-9)` / `assert_abs_diff_eq!`，失败信息里带差值；`f64::total_cmp` 则用于**排序**（见第 13 章），不是比较相等。NaN 永远不等于任何值（包括自己），所以 `assert_eq!(f64::NAN, f64::NAN)` 必失败，用 `.is_nan()`。

### 11.5.5 并行、隔离与共享状态

测试**并行**跑在同一个**进程**里。同一进程共享的东西，就是潜在的竞态来源：

| 共享资源 | 风险 | 对策 |
|---|---|---|
| 全局 `static` 可变状态 | 一个测试改了，另一个读到脏值 | 每个测试自己的数据；必须共享就加锁（下） |
| 环境变量 `std::env::set_var` | 进程级全局。**edition 2024 里 `set_var` 是 `unsafe`** | 尽量别在测试里改；把配置作为参数传入 |
| 当前工作目录 `set_current_dir` | 进程级全局 | 用绝对路径 |
| 固定文件名 / 固定端口 | 并行的测试写同一个文件、抢同一个端口 | 临时目录 + 唯一名；端口绑 `0` 让系统分配 |
| 数据库 / 外部服务 | 数据互相污染 | 每个测试自己的 schema/事务/容器 |

确实需要“同一时刻只有一个测试”时，用一把全局锁串行化它们：

```rust
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

static SERIAL: Mutex<()> = Mutex::new(());
static SHARED: AtomicUsize = AtomicUsize::new(0);

// 前一个持锁的测试 panic 会让锁"中毒"；取回内部值继续用，别让一个失败连累其它测试
fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a() {
        let _guard = serial();
        SHARED.store(1, Ordering::SeqCst);
        std::thread::sleep(std::time::Duration::from_millis(20));
        assert_eq!(SHARED.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn b() {
        let _guard = serial();
        SHARED.store(100, Ordering::SeqCst);
        std::thread::sleep(std::time::Duration::from_millis(20));
        assert_eq!(SHARED.load(Ordering::SeqCst), 100);
    }
}
```

> 🛠️ 社区实践：[`serial_test`](https://crates.io/crates/serial_test) 把上面这套包成 `#[serial]` 属性，可以按“组”串行（`#[serial(db)]`），其它测试仍然并行，比整个 `--test-threads=1` 快得多。
>
> 💡 小知识：`thread_local!` 在测试里天然隔离：libtest 给**每个测试单独起一个线程**，各有各的 thread-local 副本。我用两个都对同一个 `thread_local` 加一再断言等于 1 的测试验证过，默认并行和 `--test-threads=1` 下都通过。`c11_test_fixtures` 里有 `thread_local_is_isolated`。（这是 libtest 的实现行为，不是语言保证，别让设计依赖它。）
>
> ⚠️ 坑：失败的并行测试**很难复现**，因为取决于调度。排查第一步：`cargo test -- --test-threads=1` 能否消除失败？能，就说明有共享状态，别满足于“串行就绿了”，去找共享点。

### 11.5.6 临时目录与文件

不要在仓库目录里写测试产物（会污染 git，并行时还会互相覆盖）。两个选项：

- **只用标准库**：`std::env::temp_dir()` + 进程号 + 递增序号，配合上面的 RAII `TempDir`。见 `c11_test_fixtures`。
- **用 `tempfile`**（推荐，真实项目）：

```rust,ignore
// Cargo.toml: [dev-dependencies] tempfile = "3"
#[test]
fn writes_config() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;          // drop 时自动递归删除
    let path = dir.path().join("config.toml");
    std::fs::write(&path, "a = 1")?;
    assert_eq!(std::fs::read_to_string(path)?, "a = 1");
    Ok(())
}
```

### 11.5.7 用 trait 手写 mock（Mocking via Traits）

Rust 没有运行时反射，没法像 Java 的 Mockito 那样“动态替换类的方法”。惯用做法是**依赖倒置**：业务代码依赖 **trait**，正式运行注入真实实现，测试注入手写的假实现（mock / fake / stub）。

```rust
use std::cell::RefCell;

trait Notifier {
    fn send(&self, msg: &str) -> Result<(), String>;
}

struct AlertService<'a, N: Notifier> {
    notifier: &'a N,
    threshold: f64,
}

impl<N: Notifier> AlertService<'_, N> {
    fn check(&self, temp: f64) -> Result<bool, String> {
        if temp > self.threshold {
            self.notifier.send(&format!("温度 {temp:.1} 超标"))?;
            Ok(true)
        } else {
            Ok(false)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct MockNotifier {
        sent: RefCell<Vec<String>>, // &self 方法里也要记录调用 -> 内部可变性
    }

    impl Notifier for MockNotifier {
        fn send(&self, msg: &str) -> Result<(), String> {
            self.sent.borrow_mut().push(msg.to_owned());
            Ok(())
        }
    }

    #[test]
    fn sends_alert_when_hot() {
        let n = MockNotifier { sent: RefCell::new(vec![]) };
        let svc = AlertService { notifier: &n, threshold: 30.0 };
        assert_eq!(svc.check(31.0), Ok(true));
        assert_eq!(n.sent.borrow().len(), 1);
    }
}
```

完整版（带 `Clock` 依赖、失败注入、边界值、夜间静默）见 `lab/src/bin/c11_mock_trait.rs`。

选择 trait 约束还是 `dyn Trait`？测试里两种都可以：泛型 `N: Notifier`（静态分发，零开销，上面用的）或 `Box<dyn Notifier>`（动态分发，结构体里不用带泛型参数）。选择理由见 [ch10-traits.md](ch10-traits.md)。

> 🛠️ 社区实践：[`mockall`](https://crates.io/crates/mockall) 用 `#[automock]` 自动为 trait 生成 mock，支持 `.expect_send().times(1).returning(..)` 这种链式声明；规模大了值得用。小项目手写 mock 反而更直观。另一类做法是**尽量不 mock**：把逻辑写成纯函数（输入→输出），IO 留在边缘，纯函数用不着 mock。
>
> 🧠 对比：Swift 里这就是“协议 + 依赖注入 + 测试替身”，完全同构。

### 11.5.8 `#[cfg(test)]` 的更多用法

`#[cfg(test)]` 不只能修饰 `mod tests`，任何条目都可以：

```rust
pub struct Config {
    pub name: String,
}

impl Config {
    // 只在测试里存在的构造函数，正式代码里没有
    #[cfg(test)]
    pub fn for_test() -> Config {
        Config { name: "test".to_string() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds() {
        assert_eq!(Config::for_test().name, "test");
    }
}
```

| 想要 | 写法 |
|---|---|
| 只在 `cargo test` 编译 | `#[cfg(test)]` |
| 只在 debug 构建运行（含测试） | `#[cfg(debug_assertions)]` / `debug_assert!` |
| 只测试时才用到的依赖 | `Cargo.toml` 的 `[dev-dependencies]` |
| 集成测试里也要的辅助代码 | 放在 `tests/common/mod.rs`，或用 feature 开关公开出来 |

> ⚠️ 坑：`#[cfg(test)]` 的辅助代码**集成测试看不到**（集成测试把库当外部 crate 编译，那时库不带 `cfg(test)`）。

## 11.6 属性测试（Property-based Testing）：proptest

普通测试是“我想到的几个输入”。属性测试是：**写一条对任意输入都应成立的性质，让框架随机生成几百组输入去撞它**；撞出失败后，框架还会自动**缩小**（shrink）输入，给你一个最小反例。

典型的性质：

| 性质 | 例子 |
|---|---|
| 往返（roundtrip） | `decode(encode(x)) == x` |
| 幂等 | `sort(sort(v)) == sort(v)` |
| 不变量 | 去重排序的结果严格递增，元素都来自输入 |
| 与参考实现一致 | 优化版 `fast(x) == naive(x)` |
| 不崩溃 | 随便喂什么都不 panic |

`lab-ext/src/bin/e11_proptest.rs` 的核心写法（`proptest` 在 `lab-ext/Cargo.toml` 里是 `[dev-dependencies]`，所以只能用 `cargo test` 跑）：

```rust,ignore
use proptest::prelude::*;

proptest! {
    // 性质：往返
    #[test]
    fn rle_roundtrip(s in "[a-c]{0,30}") {            // 正则字符串策略
        prop_assert_eq!(rle_decode(&rle_encode(&s)), s);
    }

    // 性质：结果有序、无相邻重复
    #[test]
    fn no_adjacent_duplicates(v in proptest::collection::vec(any::<i32>(), 0..50)) {
        let out = dedup_sorted(v.clone());
        prop_assert!(out.windows(2).all(|w| w[0] < w[1]));
        prop_assert!(out.iter().all(|x| v.contains(x)));
    }
}
```

运行：

```bash
cargo test -p lab-ext --bin e11_proptest
```

```text
running 7 tests
test tests::buggy_property_for_shrink_demo ... ignored, 故意失败，用 -- --ignored 观察 shrink 的输出
test tests::example_based ... ok
test tests::clamp_to_range_stays_in_range ... ok
test tests::reverse_twice_is_identity ... ok
test tests::dedup_is_idempotent ... ok
test tests::no_adjacent_duplicates ... ok
test tests::rle_roundtrip ... ok

test result: ok. 6 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.02s
```

故意写一个错的性质“任意两个 `u8` 相加都不会溢出”，用 `-- --ignored` 跑，看缩小的结果：

```text
Test failed: a=191, b=65 溢出 at lab-ext/src/bin/e11_proptest.rs:145.
minimal failing input: a = 191, b = 65
	successes: 0
	local rejects: 0
	global rejects: 0
```

191 + 65 = 256 恰好是溢出的**边界**：框架一路把 `a`、`b` 往小了缩，缩到再小就不溢出为止。每次运行的随机种子不同，所以具体的 `a`/`b` 会变，但**和一定刚好等于 256**。

> ⚠️ 坑：proptest 默认把失败用例写进源文件旁边的 `proptest-regressions/` 文件，下次先重放。在 **bin 目标**里它找不到 `lib.rs`/`main.rs`，会警告 `FileFailurePersistence::SourceParallel set, but failed to find lib.rs or main.rs`，并在源码旁边生成 `.proptest-regressions` 文件。demo 里用 `ProptestConfig { failure_persistence: None, .. }` 关掉了。**库项目里保持默认并把 `proptest-regressions/` 提交进 git**。
>
> 🛠️ 社区实践：[`quickcheck`](https://crates.io/crates/quickcheck) 是另一个老牌库；[`arbitrary`](https://crates.io/crates/arbitrary) + `cargo fuzz` 做**覆盖率引导的模糊测试**，适合解析器、协议代码；`PROPTEST_CASES=5000 cargo test` 能临时加大用例数。
>
> 🧠 对比：Haskell 的 QuickCheck 是它们的祖师爷；Swift 有 SwiftCheck，Python 有 Hypothesis。

## 11.7 工具箱：nextest、覆盖率、快照、基准……

### 11.7.1 cargo-nextest：更快、更清晰的测试运行器

```bash
cargo install cargo-nextest --locked      # 或 cargo binstall cargo-nextest
cargo nextest run                          # 替代 cargo test
cargo nextest run -E 'test(math)'          # 过滤表达式
cargo nextest run --retries 2              # 自动重试 flaky 测试
```

> 🛠️ 社区实践：nextest **每个测试一个独立进程**（libtest 是一个进程里多线程），带来三个好处：并行更充分、全局状态天然隔离（11.5.5 的那堆竞态大部分消失）、能给单个测试设超时/重试。**缺点：不运行文档测试**，所以 CI 里通常再补一行 `cargo test --doc`。
>
> 本机上我没有装 nextest（`cargo nextest --version` 报 `no such command`），上面的命令来自其文档，**[未验证]**；详见 [x04-toolchain-and-workflow.md](x04-toolchain-and-workflow.md)。

### 11.7.2 覆盖率

```bash
cargo install cargo-llvm-cov --locked      # 基于 LLVM 的源码级覆盖率
cargo llvm-cov                             # 终端汇总
cargo llvm-cov --html --open               # HTML 报告
```

[`cargo-tarpaulin`](https://crates.io/crates/cargo-tarpaulin) 是另一个选择，对 Linux 支持最好。macOS 上更推荐 `cargo-llvm-cov`。**[未验证]**（本机未安装）。

### 11.7.3 快照测试（snapshot testing）：insta

输出很大、很结构化（JSON、AST、错误信息）时，手写期望值很累。`insta` 的做法：第一次运行把输出存成 `.snap` 文件，以后每次对比；有差异就展示 diff，你用 `cargo insta review` 决定是 bug 还是预期变化。

```rust,ignore
#[test]
fn renders_report() {
    let out = render_report(&data());
    insta::assert_snapshot!(out);            // 或 assert_debug_snapshot! / assert_json_snapshot!
}
```

### 11.7.4 基准测试（benchmark）

稳定版里 `#[bench]` **不可用**（只在 nightly）。社区标准是 [`criterion`](https://crates.io/crates/criterion)（统计分析、回归检测、HTML 图表）或更轻的 [`divan`](https://crates.io/crates/divan)：

```toml
# Cargo.toml
[dev-dependencies]
criterion = "0.5"   # 版本号仅示例，以 crates.io 当前版本为准

[[bench]]
name = "my_bench"
harness = false        # 让 criterion 自己提供 main
```

```bash
cargo bench
```

> 💡 小知识：想粗略比较两种写法，也可以像 `lab/src/bin/d05_timing_blackbox.rs` 那样用 `std::time::Instant` + `std::hint::black_box`（防止编译器把被测计算优化掉）。但要结论可靠还是用 criterion。详见 [x05-debugging-and-performance.md](x05-debugging-and-performance.md)。

### 11.7.5 其它值得知道的

| 工具 | 干什么 |
|---|---|
| `cargo test --no-run` | 只编译测试，检查“测试能编译”，CI 里预热 |
| `cargo miri test` | 在解释器里跑测试，检测 `unsafe` 里的未定义行为（需要 nightly） |
| `cargo mutants` | **变异测试**：自动改你的代码（把 `+` 改成 `-`），看测试会不会失败；失败不了说明测试没覆盖 |
| `cargo fuzz` | 模糊测试 |
| `assert_cmd` + `predicates` | 黑盒测命令行程序 |
| `wiremock` / `httpmock` | 起一个本地 HTTP mock server |
| `#[tokio::test]` | 异步测试，见 [第 17 章](ch17-async.md) |
| `cargo clippy --tests` | 对测试代码也跑 clippy（`-p lab --bin xxx --profile test` 也可以） |

## 速查表

| 想做什么 | 写法/关键字 | 见哪一节 |
|---|---|---|
| 声明测试 | `#[test] fn x() { .. }` | 11.1.1 |
| 只在测试时编译 | `#[cfg(test)] mod tests { use super::*; .. }` | 11.1.1 / 11.3.1 |
| 断言真/假 | `assert!(cond)` / `assert!(!cond)` | 11.1.2 |
| 断言相等/不等 | `assert_eq!(a, b)` / `assert_ne!(a, b)` | 11.1.3 |
| 失败时带信息 | `assert!(c, "msg {x}")` | 11.1.4 |
| 应该 panic | `#[should_panic(expected = "子串")]` | 11.1.5 |
| 测试里用 `?` | `fn t() -> Result<(), Box<dyn Error>>` | 11.1.6 |
| 断言枚举变体 | `assert!(matches!(x, Pat))` | 11.5.3 |
| 浮点比较 | `(a - b).abs() < eps` / `approx` crate | 11.5.4 |
| 串行跑 | `cargo test -- --test-threads=1` | 11.2.1 |
| 看 println 输出 | `-- --nocapture` / `--show-output` | 11.2.2 |
| 按名字跑 | `cargo test name` / `-- --exact` / `-- --skip` | 11.2.3 |
| 跳过慢测试 | `#[ignore]`，`-- --ignored` / `--include-ignored` | 11.2.4 |
| 列出所有测试 | `cargo test -- --list` | 11.2.3 |
| 只跑某类 | `--lib` / `--test x` / `--doc` / `--bins` | 11.3.2 |
| 只编译不运行 | `cargo test --no-run` | 11.3.2 |
| 测私有函数 | 子模块 `use super::*` 直接调用 | 11.3.1 |
| 集成测试 | `tests/*.rs`，`use my_crate::..` | 11.3.2 |
| 集成测试共用代码 | `tests/common/mod.rs` | 11.3.2 |
| 黑盒测二进制 | `env!("CARGO_BIN_EXE_<name>")` | 11.3.3 |
| 文档测试 | `///` 里的代码块，`cargo test --doc` | 11.4 |
| 夹具 / 清理 | 辅助函数 + `Drop`（RAII） | 11.5.1 |
| 一次性全局初始化 | `std::sync::Once` / `OnceLock` | 11.5.1 |
| 参数化 | 循环表 / `macro_rules!` / `rstest` | 11.5.2 |
| 串行化共享状态 | `static Mutex<()>` / `serial_test` | 11.5.5 |
| 手写 mock | trait + 假实现 | 11.5.7 |
| 属性测试 | `proptest!` | 11.6 |
| 更快的运行器 | `cargo nextest run` | 11.7.1 |
| 覆盖率 | `cargo llvm-cov` | 11.7.2 |
| 基准 | `criterion` / `divan` | 11.7.4 |

## 常见编译错误

以下均来自 `rustc --edition 2024 --test` 的真实输出（节选）。

**1. E0369 / E0277：`assert_eq!` 的类型没实现 `PartialEq` / `Debug`**

```rust,compile_fail,E0369
struct P {
    x: i32,
}

fn main() {
    assert_eq!(P { x: 1 }, P { x: 1 });
}
```

```text
error[E0369]: binary operation `==` cannot be applied to type `P`
note: an implementation of `PartialEq` might be missing for `P`
help: consider annotating `P` with `#[derive(PartialEq)]`

error[E0277]: `P` doesn't implement `Debug`
  = note: add `#[derive(Debug)]` to `P` or manually `impl Debug for P`
```

修：`#[derive(Debug, PartialEq)]`。只补一个会剩下另一个错。

**2. E0277：比较的两边类型之间没有 `PartialEq`**

```rust,compile_fail,E0277
fn main() {
    assert_eq!(1, "1");
}
```

```text
error[E0277]: can't compare `{integer}` with `&str`
  = help: the trait `PartialEq<&str>` is not implemented for `{integer}`
```

**3. 测试函数不能有参数**（无错误码）

```text
error: functions used as tests can not have any arguments
 --> e3.rs:2:1
  |
2 | fn t(x: i32) { assert_eq!(x, 1); }
```

参数化请用循环/宏/`rstest`。

**4. E0277：测试返回了不合法的类型**

```text
error[E0277]: the trait bound `i32: Termination` is not satisfied
 --> e4.rs:2:11
  |
2 | fn t() -> i32 { 1 }
  |           ^^^ the trait `Termination` is not implemented for `i32`
```

测试只能返回 `()` 或 `Result<(), E: Debug>`（或其它实现了 `Termination` 的类型）。

**5. E0277：在返回 `()` 的测试里用 `?`**

```rust,compile_fail,E0277
fn main() {
    let r: Result<i32, String> = Ok(1);
    let v = r?;
    assert_eq!(v, 1);
}
```

```text
error[E0277]: the `?` operator can only be used in a function that returns `Result` or `Option` (or another type that implements `FromResidual`)
  | this function should return `Result` or `Option` to accept `?`
```

修：把测试签名改成 `-> Result<(), Box<dyn Error>>` 并在末尾 `Ok(())`。

**6. E0603：集成测试里调用私有函数**

```rust,compile_fail,E0603
mod m {
    fn private() -> i32 {
        1
    }
}

fn main() {
    assert_eq!(m::private(), 1);
}
```

```text
error[E0603]: function `private` is private
note: the function `private` is defined here
```

集成测试只能用公开 API。想测私有的，写成同文件的单元测试。

**7. E0425 / E0422：`tests` 模块里忘了 `use super::*;`**

```text
error[E0425]: cannot find function `add` in this scope
error[E0422]: cannot find struct, variant or union type `Rectangle` in this scope
```

**8. E0432：二进制 crate 的 `tests/` 里 `use` 自己的函数**

```text
error[E0432]: unresolved import `bincrate`
 --> tests/t.rs:1:5
  |
1 | use bincrate::add;
  |     ^^^^^^^^ use of unresolved module or unlinked crate `bincrate`
```

修：拆出 `src/lib.rs`，把逻辑放进去，`main.rs` 只做胶水。

**9. `#[should_panic]` 与返回 `Result` 不兼容**（无错误码）

```text
error: functions using `#[should_panic]` must return `()`
```

## 动手实验

1. `cargo test -p lab --bin c11_test_basics`，对照 11.1 看每个断言宏的写法。再 `-- --ignored`，观察 `assert_eq!` 的 left/right 失败输出。
2. `cargo test -p lab --bin c11_test_control -- --test-threads=1` 与默认模式比较 `finished in`；用 `--nocapture`、`--show-output`、`--skip slow`、`tests::math::add_small -- --exact`、`-- --list` 各跑一遍。
3. `cargo test -p lab --bin c11_test_fixtures -- --nocapture --test-threads=1`：观察 `[fixture] 清理` 的打印顺序，确认 panic 的测试也被清理。然后去掉 `shared_counter_*` 里的 `let _guard = serial();`，用 `--test-threads=8` 多跑几遍，看是否出现竞态（不一定每次都出）。
4. `cargo test -p lab --bin c11_mock_trait`：把阈值判断的 `>` 改成 `>=`，哪一个测试名失败？再删掉 `MockNotifier::send` 里的 `push`，又是哪个？
5. `cargo test -p lab-ext --bin e11_proptest`；`PROPTEST_CASES=5 ...` 与 `PROPTEST_CASES=5000 ...` 比较耗时；`-- --ignored` 看缩小。再把 `dedup_sorted` 里的 `v.dedup()` 删掉，看 proptest 如何缩小反例。
6. `cargo test -p lab --bin p03_minigrep`：这是第 12 章项目的单元测试。把 `search` 的 `contains` 改成 `starts_with`，看哪几个测试失败。
7. 自己建一个沙箱，复现 11.3：
   ```bash
   cd /tmp && cargo new adder --lib && cd adder
   mkdir -p tests/common
   # 写 tests/integration_test.rs 与 tests/common/mod.rs，cargo test 看 Running 了几批
   ```
   然后把 `tests/common/mod.rs` 改名为 `tests/common.rs`，观察输出里多出的 `Running tests/common.rs`、`running 0 tests`。

## 自测题

<details>
<summary>1. `cargo test` 运行时，你写在 `src/main.rs` 里的 `fn main` 会被执行吗？</summary>

不会。cargo 用 `--test` 编译出一个由编译器自动生成 `main` 的测试二进制，那个 `main` 负责收集并运行所有 `#[test]` 函数。
</details>

<details>
<summary>2. 为什么 `#[should_panic]` 最好加 `expected = "..."`？</summary>

只写 `#[should_panic]` 时任何原因的 panic 都算通过，比如代码里别的 bug 引起的 `unwrap()` 失败。`expected` 要求 panic 信息**包含**给定子串，才能确认是“你预期的那个 panic”。
</details>

<details>
<summary>3. `#[cfg(test)]` 起什么作用？为什么集成测试用不到单元测试里的辅助函数？</summary>

`#[cfg(test)]` 让条目只在 `cargo test` 时编译。集成测试把库当作普通外部依赖编译，那时库**不是**以 test 配置编译的，所以库里 `#[cfg(test)]` 的代码不存在。
</details>

<details>
<summary>4. 为什么集成测试共用的 setup 要放在 `tests/common/mod.rs`，而不是 `tests/common.rs`？</summary>

`tests/` 根下的每个 `.rs` 文件都被当成一个独立的测试 crate，会在输出里多一段 `Running tests/common.rs`、`running 0 tests`。放进子目录 `common/mod.rs` 则不会被当作测试入口。
</details>

<details>
<summary>5. 只有 `src/main.rs` 的二进制 crate 为什么没法做常规的集成测试？怎么办？</summary>

二进制 crate 不导出任何条目，`tests/` 里 `use my_bin::foo` 会得到 E0432。办法：把逻辑拆进 `src/lib.rs`，`main.rs` 只做胶水；或者黑盒测试，用 `env!("CARGO_BIN_EXE_<名>")` 拿到可执行文件路径用 `Command` 运行它。
</details>

<details>
<summary>6. 测试默认并行，会带来什么问题？有哪几种应对方法？</summary>

同一进程里的共享状态（全局 static、环境变量、当前目录、固定文件名/端口）会互相干扰。应对：每个测试用独立资源（临时目录+唯一名、端口 0）；必须共享就加锁（`static Mutex<()>` / `serial_test`）；最后手段是 `--test-threads=1`；或改用 nextest（每个测试一个进程）。
</details>

<details>
<summary>7. `--ignored` 和 `--include-ignored` 有什么区别？</summary>

`--ignored` 只运行被 `#[ignore]` 标记的测试；`--include-ignored` 运行全部（普通的 + ignored 的）。
</details>

<details>
<summary>8. 文档测试对二进制 crate 生效吗？默认怎么编译？</summary>

不生效，只对库 crate 的公开 API。每个代码块被包进 `fn main` 单独编译（edition 2024 起为加速会合并编译，`standalone_crate` 可让某个块独立）。`no_run` 只编译不运行，`ignore` 都不做，`compile_fail` 要求编译失败。
</details>

<details>
<summary>9. 为什么不能写 `assert_eq!(0.1 + 0.2, 0.3)`？应该怎么写？</summary>

浮点有舍入误差，这条断言会失败。用 `(a - b).abs() < eps`，数值大时用相对误差，或用 `approx` crate 的 `assert_relative_eq!`。
</details>

<details>
<summary>10. 测试函数里想对一个返回 `Result` 的调用断言“它会失败”，该怎么写？</summary>

别用 `?`（那会让测试失败）。写 `assert!(op().is_err())`，或更精确的 `assert!(matches!(op(), Err(MyError::X(_))))`。
</details>

## 关键词索引

- `#[cfg(test)]` → 11.1.1、11.3.1、11.5.8
- `#[ignore]`、`--ignored`、`--include-ignored` → 11.2.4
- `#[should_panic]`、`expected` → 11.1.5
- `#[test]` → 11.1.1
- `assert!`、`assert_eq!`、`assert_ne!` → 11.1.2、11.1.3
- `assert_cmd` → 11.3.3、11.7.5
- `CARGO_BIN_EXE_<name>` → 11.3.3
- `compile_fail`、`no_run`、`standalone_crate` → 11.4
- `criterion`、`divan` → 11.7.4
- `debug_assert!` → 11.1.2
- `dev-dependencies` → 11.5.8、11.6
- doc tests（文档测试）→ 11.4
- `Drop`（夹具清理）→ 11.5.1
- `f64::EPSILON`、`approx` → 11.5.4
- fixture（夹具）→ 11.5.1
- `--exact`、`--skip`、`--list` → 11.2.3
- `insta` → 11.7.3
- integration tests（集成测试）、`tests/`、`tests/common/mod.rs` → 11.3.2
- libtest → 11.1.1
- `matches!` → 11.5.3
- `mockall` → 11.5.7
- mock（trait 注入）→ 11.5.7
- `--no-fail-fast`、`--no-run` → 11.1.1、11.3.2
- `--nocapture`、`--show-output` → 11.2.2
- `nextest` → 11.7.1
- `Once`、`OnceLock` → 11.5.1
- `proptest`、shrink → 11.6
- `pretty_assertions` → 11.1.3
- `rstest`、`test-case` → 11.5.2
- `serial_test` → 11.5.5
- `tempfile` → 11.5.6
- `--test-threads` → 11.2.1
- unit tests（单元测试）→ 11.3.1
- `use super::*` → 11.1.1

## 扩展阅读

官方：

- [The Book, ch11](https://doc.rust-lang.org/book/ch11-00-testing.html)
- [The Rust Reference：Testing attributes](https://doc.rust-lang.org/reference/attributes/testing.html)
- [The rustdoc book：Documentation tests](https://doc.rust-lang.org/rustdoc/write-documentation/documentation-tests.html)
- [The Cargo Book：cargo test](https://doc.rust-lang.org/cargo/commands/cargo-test.html) 与 [Target selection / tests](https://doc.rust-lang.org/cargo/reference/cargo-targets.html#tests)
- [Rust by Example：Testing](https://doc.rust-lang.org/rust-by-example/testing.html)

社区：

- [nextest](https://nexte.st/) · [proptest book](https://proptest-rs.github.io/proptest/) · [insta](https://insta.rs/) · [criterion](https://bheisler.github.io/criterion.rs/book/) · [rstest](https://crates.io/crates/rstest) · [tempfile](https://crates.io/crates/tempfile) · [mockall](https://crates.io/crates/mockall) · [assert_cmd](https://crates.io/crates/assert_cmd) · [cargo-llvm-cov](https://crates.io/crates/cargo-llvm-cov) · [cargo-mutants](https://mutants.rs/)
- Alex Kladov（matklad）的 *How to Test*：讲“测试应该通过**边界**而非**内部**”的思路，rust-analyzer 的测试风格就来自这里。
