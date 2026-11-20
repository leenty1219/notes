# 第 2 章 编写猜数字游戏(Programming a Guessing Game)

> 对应官方：[ch02-00 Programming a Guessing Game](https://doc.rust-lang.org/book/ch02-00-guessing-game-tutorial.html)
>
> 配套演示：
> - `cargo run -p lab --bin c02_read_line`(第一步:读一行输入,默认用“假键盘”)
> - `cargo run -p lab --bin c02_parse_and_match`(parse、遮蔽、`match Ordering`)
> - `cargo run -p lab --bin c02_guess_game`(纯标准库的完整游戏,默认脚本输入;`-- --interactive` 真玩)
> - `cargo run -p lab-ext --bin x02_guess_rand`(用 `rand` 0.9;默认脚本玩家用二分法玩一局)
> - `seq 1 100 | cargo run -p lab-ext --bin x02_guess_book`(官方书的最终清单,逐字对应本章最后一个完整代码)
>
> 难度：入门 · 阅读时间：约 60 分钟

## 本章你会学到

这一章是“先上手再说”:不系统讲语法,而是用一个小游戏把 Rust 的基本零件串起来。每个零件后面的章节都会展开,这里只要求你“见过”。

- `let` / `let mut`、`String::new()`、关联函数(`::`)和方法(`.`)
- 标准输入:`io::stdin().read_line(&mut s)`,为什么要传 `&mut`
- `Result` / `Ok` / `Err` / `.expect()`
- `println!` 的占位符
- 外部依赖 `rand`:`Cargo.toml`、`cargo add`、SemVer、`Cargo.lock`、`cargo update`
- trait 必须在作用域里才能调用它的方法(`use rand::Rng;`)
- `match` + `Ordering`,必须覆盖所有情况
- `parse::<u32>()`、遮蔽(shadowing)、类型推断为什么会让 `secret_number` 变成 `u32`
- `loop` / `break` / `continue`,处理无效输入而不崩溃
- 官方书用 `rand 0.10`、本仓库用 `rand 0.9`:差在哪

游戏规则:程序随机想一个 1 到 100 的整数,你不断猜,程序回答“太小 / 太大”,猜中就结束。

```text
          ┌────────────────────────────────────────────┐
          │ 开局:随机生成 secret_number(1..=100)      │
          └──────────────────────┬─────────────────────┘
                                 ▼
                ┌──────────────► loop ◄───────────────┐
                │                 │                   │
                │   读一行输入 → trim → parse 成 u32  │
                │                 │                   │
                │      Err(不是数字)── continue ──────┤
                │                 │ Ok(guess)         │
                │         guess.cmp(&secret_number)   │
                │       ┌─────────┼──────────┐        │
                │     Less     Greater     Equal      │
                │  "Too small"  "Too big"  "You win!" │
                └───────┘          └─────────┘ break ──► 结束
```

## 设置新项目(Setting Up a New Project)

官方的做法:

```sh
cargo new guessing_game
cd guessing_game
```

生成的 `Cargo.toml` 和 `src/main.rs` 就是第 1 章讲过的那两个文件(`edition = "2024"`,一个 Hello World)。`cargo run` 先用这个 Hello World 确认环境没问题:

```text
$ cargo run
   Compiling guessing_game v0.1.0 (file:///projects/guessing_game)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.08s
     Running `target/debug/guessing_game`
Hello, world!
```

> 💡 小知识：**你不需要真的 `cargo new`**。本仓库已经为你准备好了运行入口:纯标准库版本在 `lab/src/bin/c02_guess_game.rs`,`rand` 版本在 `lab-ext/src/bin/x02_guess_rand.rs`,官方最终清单在 `lab-ext/src/bin/x02_guess_book.rs`。想体会“从零搭项目”的完整感觉,可以在 `/tmp` 下 `cargo new guessing_game --name guessing_game` 跟着本章一步步敲。

> 🛠️ 社区实践：`cargo new` 的项目名习惯用 `snake_case`(下划线)。项目名里有连字符 `-` 也行,但代码里引用时要换成 `_`。

## 处理一次猜测(Processing a Guess)

程序的第一部分:要求用户输入、读入、原样打印。把下面的代码放进 `src/main.rs`(官方的 Listing 2-1):

```rust,no_run
use std::io;

fn main() {
    println!("Guess the number!");

    println!("Please input your guess.");

    let mut guess = String::new();

    io::stdin()
        .read_line(&mut guess)
        .expect("Failed to read line");

    println!("You guessed: {guess}");
}
```

这段话包含的信息很多,逐行拆。

### `use std::io;` 与 prelude

```rust
use std::io;

fn main() {
    let _stdin = io::stdin();
}
```

要读用户输入,得先把 **`io` 模块**带进作用域。`io` 属于标准库 `std`,写成 `use std::io;` 后,下面就能用短名字 `io::stdin()`。不写 `use` 的话,可以直接写全路径 `std::io::stdin()`,效果完全一样,只是啰嗦。

为什么 `String`、`println!`、`Result` 不用 `use`?因为 Rust 有一个 **prelude(预导入集合)**:标准库里最常用的一小撮东西,会被自动带进**每一个**模块的作用域。不在 prelude 里的,才需要 `use`。

> 🔍 想不起名字时:prelude 里有什么?`Option` / `Some` / `None`、`Result` / `Ok` / `Err`、`String`、`Vec`、`Box`、`ToString` / `ToOwned`、`Clone` / `Copy`、`Drop`、`Iterator` 及其相关(`IntoIterator`、`Extend`、`DoubleEndedIterator`、`ExactSizeIterator`)、`From` / `Into`、`TryFrom` / `TryInto`(2021 版次起)、`Default`、`PartialEq` / `Eq` / `PartialOrd` / `Ord`、`AsRef` / `AsMut`、函数 `drop`,以及 `Fn` / `FnMut` / `FnOnce`。完整列表在 `std::prelude` 的文档里。**`Ordering`、`io`、`HashMap`、`Rc` 不在里面**,要自己 `use`。

> 🧠 对比:`use` 相当于 Swift / Java / Python 的 `import`,但**粒度不同**:Rust 可以只引入一个具体的函数、类型,或者只引入一个模块名(像这里的 `io`),约定俗成:**函数用到的是父模块名(`io::stdin()`),类型和 trait 直接引入名字(`use std::cmp::Ordering;`)**。

### `fn main()` 和 `println!`

`fn main()` 是程序入口(第 1 章),前两个 `println!` 打印提示。没什么新东西。

### 用变量存储值(Storing Values with Variables)

```rust
fn main() {
    let apples = 5; // 不可变
    let mut bananas = 5; // 可变
    bananas += 1;
    println!("{apples} {bananas}");
}
```

`let` 语句创建变量并绑定一个值。**变量默认不可变**:绑定之后不能再赋别的值,除非声明时加 `mut`。第 3 章 3.1 节详细讲为什么这样设计。回到游戏里:

```rust
fn main() {
    let mut guess = String::new();
    println!("{guess:?}");
}
```

`let mut guess` 声明一个**可变**变量 `guess`,因为后面 `read_line` 要往里面追加内容。等号右边是 `String::new()` 的结果:

- **`String`** 是标准库的字符串类型:可增长的、UTF-8 编码的文本,**拥有**自己的堆内存
- **`::`** 表示 `new` 是 `String` 的**关联函数**(associated function):属于类型本身,而不是某个实例。Swift 里叫 static / class func,Java 里叫 static method
- **`new`** 在很多类型上都有,约定俗成表示“造一个新的、空的/默认的实例”

整行的意思:创建一个可变变量,绑定到一个新的、空的 `String`。

> 🧠 对比:`String::new()` 像 Swift 的 `String()` 或 Java 的 `new StringBuilder()`。注意 **Rust 里“`::` 调类型的函数,`.` 调实例的方法”分得很清楚**:`String::new()` 是前者,`guess.trim()` 是后者。Rust 没有 `new` 关键字,`new` 只是一个社区约定的函数名。

### 接收用户输入(Receiving User Input)

```rust,no_run
use std::io;

fn main() {
    let mut guess = String::new();
    io::stdin().read_line(&mut guess).expect("Failed to read line");
}
```

- **`io::stdin()`** 返回一个 `std::io::Stdin`:代表终端标准输入的“句柄”
- **`.read_line(&mut guess)`** 在这个句柄上调用方法:读一行,**追加**到传进去的字符串末尾(不是覆盖!)。所以参数要是可变的
- **`&mut guess`**:`&` 表示传的是**引用**(reference),让多处代码访问同一份数据而不必复制;`mut` 表示这个引用允许修改数据。引用和变量一样**默认不可变**,所以必须写 `&mut guess`,而不是 `&guess`(第 4 章细讲)

> 🧠 对比:C 里是 `fgets(buf, size, stdin)` 往你给的缓冲区里写;这里 `read_line` 往你给的 `String` 里写,**会自动扩容,没有缓冲区溢出**。Swift 的 `readLine()` 返回新字符串;Rust 选“传入可变引用”的风格,是为了**复用同一块内存**(循环里清空后重用),以及把“成功/失败”留给返回值。

演示 `c02_read_line` 把这些行为逐个展示出来(默认用 `&[u8]` 当“假键盘”,不会阻塞)。实测输出(节选):

```text
[步骤2] 第一次 read_line
  返回的 n = 3(字节数,含换行)
  guess   = "42\n"  <- 注意结尾带着 \n
[步骤3] 第二次 read_line 不清空:新内容会追加在后面
  返回的 n = 6
  guess   = "42\n  7  \n"
[步骤4] 输入已经耗尽,再读一次会得到 Ok(0)(EOF,不是错误)
  返回的 n = 0
  n == 0:这是判断“输入结束”的标志
[步骤6] 中文输入:read_line 数的是字节,不是字数
  "你好\n" 的字节数 = 7(2 个汉字 × 3 字节 + 1 个换行)
```

三点要记住:

1. **追加而非覆盖**:循环里每次要读新的一行,要么 `guess.clear()`,要么像官方那样每轮新建一个 `String`
2. **返回的 `Ok(n)` 是字节数,包含结尾的 `\n`**(Windows 是 `\r\n`)
3. **EOF 返回 `Ok(0)`**,不是 `Err`:用户按 Ctrl-D(Windows 上 Ctrl-Z)结束输入、或管道输完了,都是这个信号。写循环时必须自己处理,否则会死循环

> ⚠️ 坑:`read_line` 要求输入以 Enter 结束才返回,所以拿到的字符串**一定带换行符**。很多人第一次 `parse` 失败就是这个原因,见后面“比较猜测”一节。

> 💡 小知识:`io::stdin()` 每次调用返回的是同一个全局缓冲区的句柄。需要“一次读多行”时更习惯写 `io::stdin().lock().lines()`(`lock()` 一次性拿到锁,`lines()` 返回按行的迭代器,每项是 `io::Result<String>`),或 `io::read_to_string(io::stdin())` 一次读完。

### 用 `Result` 处理潜在失败(Handling Potential Failure with Result)

`read_line` 不光把内容放进字符串,还返回一个 **`Result`** 值。`Result` 是**枚举**(enum):一个值,在若干种“变体”(variant)里**恰好是其中一种**。`Result` 有两种变体:

- **`Ok(值)`**:成功,里面装着结果(这里是读到的字节数)
- **`Err(错误)`**:失败,里面装着失败原因

`Result` 上有 `.expect(msg)` 方法:

- 如果是 `Err`:程序**崩溃(panic)**并打印你给的 `msg`
- 如果是 `Ok`:取出里面的值返回给你(这里是字节数,游戏里没用到,丢掉)

官方书代码里把一条链拆成三行,是因为太长的方法链难读。**在 `.method()` 前换行并缩进**是标准写法(rustfmt 也会这么排)。

如果你**不**调用 `.expect()` 呢?编译能通过,但有警告(实测,cargo 输出):

```text
warning: unused `Result` that must be used
  --> src/main.rs:10:5
   |
10 |     io::stdin().read_line(&mut guess);
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |
   = note: this `Result` may be an `Err` variant, which should be handled
   = note: `#[warn(unused_must_use)]` (part of `#[warn(unused)]`) on by default
help: use `let _ = ...` to ignore the resulting value
   |
10 |     let _ = io::stdin().read_line(&mut guess);
   |     +++++++
```

Rust 在**逼你**面对“可能失败”。真正的做法是写错误处理代码;这里我们的做法是“出错就崩溃”,所以用 `expect`。第 9 章专讲如何从错误中恢复。

> 🧠 对比:C 的 `fgets` 返回 `NULL` 表示失败,忘了检查就悄悄出事;Java 用受检异常;Swift 用 `throws` + `try`;Go 用 `val, err := ...`,忘了看 `err` 编译器也不管;**Rust 的 `Result` 标了 `#[must_use]`,忘记处理会得到警告**。它是一个普通的值,不是特殊的控制流。

> 🛠️ 社区实践:`expect("原因")` 和 `unwrap()` 在**原型、测试、示例**里随处可见;在**正式代码**里,库代码几乎不用(应该返回 `Result` 让调用者决定),应用代码常用 `?` 往上抛(见 [ch09](ch09-error-handling.md))。`expect` 的消息要写成“**这个调用为什么应该不会失败**”,比如 `.expect("固定的正则表达式一定合法")`,而不是重复 “failed to ...”。

### 用 `println!` 占位符打印值(Printing Values with println! Placeholders)

```rust
fn main() {
    let guess = String::from("6\n");
    println!("You guessed: {guess}");
    let x = 5;
    let y = 10;
    println!("x = {x} and y + 2 = {}", y + 2);
}
```

`{}` 是占位符(像小螃蟹的钳子,夹住一个值)。花括号里写**变量名**就是打印那个变量;花括号是**空的**就按顺序取后面逗号分隔的参数,**参数可以是表达式**。这段话输出 `x = 5 and y + 2 = 12`。

> ⚠️ 坑:`{y + 2}` 不合法,**花括号里只能是变量名**(或下标,格式规格),表达式必须放在后面当参数。完整的格式化语法见 [第 3 章“格式化输出”](ch03-common-concepts.md)。

### 测试第一部分(Testing the First Part)

```text
$ cargo run
Guess the number!
Please input your guess.
6
You guessed: 6
```

> 💡 小知识:你看到 `You guessed: 6` 后面多了一个空行(用 `cargo run` 的实际输出里是这样的),就是 `guess` 里还带着 `\n`,`println!` 又加了一个。这个现象正是下一节要处理的。

## 生成秘密数字(Generating a Secret Number)

答案每次开局应该不同。Rust 标准库**没有**随机数功能,Rust 团队提供了一个叫 `rand` 的 crate。

### 使用 crate 增加功能(Increasing Functionality with a Crate)

先分清两个词:

- **二进制 crate**(binary crate):能编译成可执行文件的,比如你正在写的这个项目
- **库 crate**(library crate):给别的程序用的代码,不能单独运行,比如 `rand`

> 🧠 对比:crate ≈ Swift 的 module / package target、Java 的 jar、npm 的 package、Python 的 package。`crates.io` ≈ npm registry / PyPI / Maven Central。

在 `Cargo.toml` 的 `[dependencies]` 下面加一行(官方当前写的是 `rand = "0.10.1"`,**本仓库用 0.9**):

```toml
[dependencies]
rand = "0.9"
```

**更推荐用命令加**(省得手抄版本号,也不会拼错名字):

```text
$ cargo add rand@0.9
      Adding rand v0.9 to dependencies
             Features as of v0.9.4:
             + alloc
             + os_rng
             + small_rng
             + std
             + std_rng
```

(后面还会列出被关掉的 feature;`cargo add` 是 Cargo 1.62 起内置的,以前要装 `cargo-edit`。)

> 🧠 对比:`rand = "0.9"` 对应 npm 的 `"rand": "^0.9"`、Swift Package Manager 的 `.package(url:, from: "0.9.0")`、CocoaPods 的 `pod 'Rand', '~> 0.9'`。

#### 版本号写法:`"0.9"` 到底是什么意思

`"0.9"` 是 `^0.9` 的简写,意思是“**任何和 0.9 在 SemVer 上兼容的版本**”。Cargo 的 SemVer 规则(以最左边第一个非零数字为准):

| 写法 | 等价于 | 允许的范围 | 备注 |
|---|---|---|---|
| `"0.9"` / `"^0.9"` | `>=0.9.0, <0.10.0` | 0.9.x | `0.x` 里,**小版本号当作破坏性版本号**,所以不会升到 0.10 |
| `"0.9.5"` | `>=0.9.5, <0.10.0` | 0.9.5 到 0.9.x | |
| `"1.2"` | `>=1.2.0, <2.0.0` | 1.2 到 1.x | 1.0 之后,主版本号才是破坏性版本号 |
| `"~1.2.3"` | `>=1.2.3, <1.3.0` | 只升补丁位 | 更保守 |
| `"=1.2.3"` | 恰好 1.2.3 | 只此一个 | 慎用,容易和别的依赖冲突 |
| `"*"` | 任意 | 一切 | crates.io 上**不允许**发布带 `*` 的包 |
| `">=1.2, <1.5"` | 手写范围 | 1.2 到 <1.5 | |

> 💡 小知识:SemVer 的承诺是“同一个兼容范围里,**公开 API 不会被破坏**”。所以官方书里的这句话——“`0.10.1` 是 `^0.10.1` 的简写,不会给你 0.11.0”——就是一个保险:只升补丁、不升破坏性版本。

加完依赖后构建(本机实测,`rand 0.9` 会拉来 8 个包):

```text
$ cargo build
   Compiling libc v0.2.191
   Compiling zerocopy v0.8.63
   Compiling getrandom v0.3.4
   Compiling cfg-if v1.0.5
   Compiling rand_core v0.9.5
   Compiling ppv-lite86 v0.2.21
   Compiling rand_chacha v0.9.0
   Compiling rand v0.9.5
   Compiling guessing_game v0.1.0 (/private/tmp/rl-BookPart1-scratch/gg)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 9.20s
```

Cargo 先从**注册表**(registry,crates.io 的索引副本)取依赖信息,下载你列出的 crate **和它们依赖的 crate**,编译所有依赖,最后编译你的项目。`cargo tree` 能画出这棵依赖树(实测):

```text
$ cargo tree
guessing_game v0.1.0 (/private/tmp/rl-BookPart1-scratch/gg)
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

再次 `cargo build`,什么都不改的话只有一行 `Finished`:依赖和你的代码都没变,不重编。改一下 `src/main.rs`,只会看到 `Compiling guessing_game` 一行,依赖不会重新编译。

> 🛠️ 社区实践:`cargo add` 还可以带 feature:`cargo add serde --features derive`;只作开发依赖:`cargo add --dev proptest`;去掉:`cargo remove rand`。`cargo tree -i rand` 反向查“谁依赖了 rand”,`cargo tree -d` 找“同一个 crate 被拉进了多个版本”。想**评估**一个 crate 能不能用:看 [crates.io](https://crates.io/) 的下载量、最近更新时间、[lib.rs](https://lib.rs/) 的分类,以及 `cargo audit`(安全公告)。

#### 确保可重复构建(Ensuring Reproducible Builds)

下周 `rand` 发布了 0.9.6,里面带了一个重要修复,**但也带了一个会让你的代码崩的回归 bug**,怎么办?Cargo 在第一次 `cargo build` 时会生成 `Cargo.lock`,记下**当时解析出来的每个依赖的精确版本**。之后构建只看 `Cargo.lock`,不再重新解析。所以你的项目会**一直停在 0.9.5**,直到你主动升级。

`Cargo.lock` 里 `rand` 的条目(本仓库根目录的真实内容):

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

三个关键字段:`version`(精确版本)、`source`(从哪下载)、`checksum`(内容哈希,防篡改)。**可执行项目的 `Cargo.lock` 要提交进版本库**,这样别人和 CI 构建的是完全相同的依赖。

#### 更新 crate 以获取新版本(Updating a Crate to Get a New Version)

想升级时用 `cargo update`:它**忽略** `Cargo.lock`,在 `Cargo.toml` 允许的范围内找最新版本,再写回 `Cargo.lock`。官方书里的例子:出了 `0.10.2` 和 `0.999.0`,`cargo update` 会升到 `0.10.2`,忽略 `0.999.0`(超出了范围)。真要升到 `0.999.x`,得自己把 `Cargo.toml` 里的版本要求改成 `"0.999.0"`。

| 命令 | 效果 |
|---|---|
| `cargo update` | 在 `Cargo.toml` 允许的范围里,**全部**升到最新 |
| `cargo update rand` / `cargo update -p rand` | 只升 `rand`(及必须跟着动的) |
| `cargo update rand --precise 0.9.4` | 把 `rand` 钉到指定版本(升或降都行) |
| `cargo update --dry-run` | 只看会升什么,不写文件 |
| `cargo build --locked` | `Cargo.lock` 要变就报错(CI 常用) |

> 🛠️ 社区实践:CI 里跑 `cargo build --locked`,保证“有人改了 `Cargo.toml` 却忘了提交 `Cargo.lock`”会被立刻发现。定期(每周/每月)开个 PR 跑 `cargo update`,配合 [Dependabot](https://docs.github.com/en/code-security/dependabot) 或 [Renovate](https://docs.renovatebot.com/) 自动化。

### 生成随机数(Generating a Random Number)

更新 `src/main.rs`(**本仓库 `rand 0.9` 版本**;官方 0.10 版见下面的对照表):

```rust,ignore
use std::io;

use rand::Rng;

fn main() {
    println!("Guess the number!");

    let secret_number = rand::rng().random_range(1..=100);

    println!("The secret number is: {secret_number}");

    println!("Please input your guess.");

    let mut guess = String::new();

    io::stdin()
        .read_line(&mut guess)
        .expect("Failed to read line");

    println!("You guessed: {guess}");
}
```

(这个程序已在 `/tmp` 的 `rand = "0.9"` 项目里按本章顺序一步步编译运行过;完整最终版的可复现代码是 `lab-ext/src/bin/x02_guess_book.rs`。)

新增的三处:

1. **`use rand::Rng;`**:把一个 **trait** 带进作用域。`random_range` 是定义在 `Rng` trait 里的方法,**trait 不在作用域里就调用不了它的方法**。这是 Rust 新手最容易撞的墙之一,下面是不写 `use` 的真实报错:

   ```text
   error[E0599]: no method named `random_range` found for struct `ThreadRng` in the current scope
      --> src/main.rs:3:37
       |
     3 |     let secret_number = rand::rng().random_range(1..=100);
       |                                     ^^^^^^^^^^^^
       |
      ::: /Users/sui/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/rand-0.9.5/src/rng.rs:161:8
       |
   161 |     fn random_range<T, R>(&mut self, range: R) -> T
       |        ------------ the method is available for `ThreadRng` here
       |
       = help: items from traits can only be used if the trait is in scope
   help: trait `Rng` which provides `random_range` is implemented but not in scope; perhaps you want to import it
       |
     2 + use rand::Rng;
       |
   ```

   编译器连要写的那行 `use rand::Rng;` 都给你了。
2. **`rand::rng()`**:返回“当前线程专属”的随机数发生器(`ThreadRng`),由操作系统给种子,不用你管理
3. **`.random_range(1..=100)`**:在区间里取一个随机数。`1..=100` 是**闭区间**(包含两端);`1..100` 是半开区间,不含 100

> ⚠️ 坑:**官方书和你的仓库版本不一样**。官方书现在(2026 年)用 `rand = "0.10.1"`,写 `use rand::prelude::*;`,方法属于 `RngExt` trait;本仓库 `lab-ext` 锁在 `rand = "0.9"`,写 `use rand::Rng;`。两边 `rand::rng().random_range(1..=100)` 这一句完全一样。网上更早的教程用 0.8 的 `thread_rng()` / `gen_range()`,在 0.9 里是**废弃**(能编译但有警告)。实测:
>
> ```text
> warning: use of deprecated function `rand::thread_rng`: Renamed to `rng`
> warning: use of deprecated method `rand::Rng::gen_range`: Renamed to `random_range`
> warning: use of deprecated method `rand::Rng::r#gen`: Renamed to `random` to avoid conflict with the new `gen` keyword in Rust 2024.
> ```
>
> | rand 版本 | 取发生器 | 区间随机数 | 取任意值 | 要引入的东西 |
> |---|---|---|---|---|
> | 0.8 及以前 | `rand::thread_rng()` | `.gen_range(1..=100)` | `.gen()` | `use rand::Rng;` |
> | **0.9(本仓库)** | `rand::rng()` | `.random_range(1..=100)` | `.random()` | `use rand::Rng;` |
> | 0.10(官方书当前) | `rand::rng()` | `.random_range(1..=100)` | [未验证] | `use rand::prelude::*;`(`RngExt`) |

> 💡 小知识:`gen` 被改名,是因为 **Rust 2024 版次把 `gen` 设为保留关键字**(给未来的“生成器”语法留位置)。想在 2024 版次里仍写 `gen`,得写成 `r#gen`(原始标识符),所以 0.9 干脆改名。

> 🔍 想不起名字时:“随机数”→ `rand` crate;“种子可复现的随机”→ `StdRng::seed_from_u64(42)`(`x02_guess_rand` 里演示);“只要一点点随机、不想引依赖”→ 标准库的 `std::hash::RandomState`(`c02_guess_game` 里演示,够玩不够安全)。`getrandom` crate 直接要操作系统的随机字节。

> 🛠️ 社区实践:看 crate 怎么用,第一步是 `cargo doc --open`:它会把你**所有依赖**的文档生成在本地并打开(点左边栏的 `rand`)。或者直接看 <https://docs.rs/rand/0.9>。别指望“凭感觉”知道要引入哪些名字。

多跑几次,每次的秘密数字都不同(这行 `println!` 只是开发时用来测试,发布前要删掉,否则游戏没法玩了):

```text
$ cargo run
Guess the number!
The secret number is: 7
Please input your guess.
4
You guessed: 4
```

## 比较猜测与秘密数字(Comparing the Guess to the Secret Number)

现在有了输入和随机数,可以比较了。Listing 2-4(**这段代码还编译不过**,下面解释):

```rust,compile_fail,E0308
use std::cmp::Ordering;
use std::io;

fn main() {
    let secret_number = 5;
    let mut guess = String::new();

    io::stdin()
        .read_line(&mut guess)
        .expect("Failed to read line");

    println!("You guessed: {guess}");

    match guess.cmp(&secret_number) {
        Ordering::Less => println!("Too small!"),
        Ordering::Greater => println!("Too big!"),
        Ordering::Equal => println!("You win!"),
    }
}
```

先看新东西:

- **`use std::cmp::Ordering;`**:引入另一个枚举 `Ordering`,它有三个变体 `Less` / `Greater` / `Equal`,是比较两个值的三种可能结果
- **`guess.cmp(&secret_number)`**:`cmp` 方法可以对**任何能比较的东西**调用,参数是要比较的对象的**引用**,返回 `Ordering`
- **`match`**:根据 `Ordering` 是哪个变体,执行对应的分支。一个 `match` 由若干**分支**(arm)构成,每个分支是 `模式 => 要执行的代码`

`match` 怎么跑:假设用户猜 50,秘密数字是 38。`50.cmp(&38)` 返回 `Ordering::Greater`。`match` 从上往下依次检查每个分支的模式:`Ordering::Less` 不匹配,跳过;`Ordering::Greater` 匹配,执行它的代码,打印 `Too big!`;`match` 结束(**第一个匹配的分支执行完就结束**,不会再看后面的)。`c02_parse_and_match` 里有演示(实测):

```text
[步骤1] cmp 返回 Ordering,三种结果
  1.cmp(&2) = Less
  2.cmp(&2) = Equal
  3.cmp(&2) = Greater
[步骤2] match 是表达式:每个分支的值类型必须一致
  猜 50 vs 答案 38:太大了
  猜 10 vs 答案 38:太小了
  猜 38 vs 答案 38:猜对了
```

> 🧠 对比:`match` 像 Swift 的 `switch`:都要求**穷尽**(列出所有可能)。区别是 Rust 的 `match` **是表达式**(有值),分支**不会 fall through**,模式比 Swift 的更强大(第 6、19 章)。比起 C 的 `switch`,没有 `break`,也不会“忘了 break 掉进下一个 case”。

> 🔍 想不起名字时:“漏了某个分支”→ **non-exhaustive patterns**(穷尽性检查)→ 错误码 **E0004**。真实报错(把 `Ordering::Equal` 分支删掉):
>
> ```text
> error[E0004]: non-exhaustive patterns: `std::cmp::Ordering::Equal` not covered
>    --> e0004.rs:4:11
>     |
>   4 |     match a.cmp(&b) {
>     |           ^^^^^^^^^ pattern `std::cmp::Ordering::Equal` not covered
>     |
>   note: `std::cmp::Ordering` defined here
>   ...
>   help: ensure that all possible cases are being handled by adding a match arm with a wildcard pattern or an explicit pattern as shown
>     |
>   6 ~         Ordering::Greater => println!("gt"),
>   7 ~         std::cmp::Ordering::Equal => todo!(),
> ```
>
> 这是 Rust 最有价值的特性之一:**以后给枚举加一个变体,所有没处理它的 `match` 都会编译失败**,不可能漏改。

### 为什么编译不过:类型不匹配

```text
error[E0308]: mismatched types
  --> src/main.rs:23:21
   |
23 |     match guess.cmp(&secret_number) {
   |                 --- ^^^^^^^^^^^^^^ expected `&String`, found `&{integer}`
   |                 |
   |                 arguments to this method are incorrect
   |
   = note: expected reference `&String`
              found reference `&{integer}`
note: method defined here
  --> /opt/homebrew/Cellar/rust/1.97.1_1/lib/rustlib/src/rust/library/core/src/cmp.rs:1000:8
```

核心是 `mismatched types`(E0308):Rust 的类型系统是**强的、静态的**,但也有**类型推断**。`let mut guess = String::new();` 没写类型,编译器推断出它是 `String`;`secret_number` 是个数字,在没有别的线索时默认推断为 **`i32`**(`{integer}` 表示“某种整数,还没定下来”)。String 和整数不能比较。

我们要把输入的 `String` **转换成数字**,才能和 `secret_number` 做数值比较。在 `read_line` 之后加一行:

```rust,no_run
use std::cmp::Ordering;
use std::io;

fn main() {
    let secret_number = 38_u32;
    let mut guess = String::new();

    io::stdin()
        .read_line(&mut guess)
        .expect("Failed to read line");

    let guess: u32 = guess.trim().parse().expect("Please type a number!");

    println!("You guessed: {guess}");

    match guess.cmp(&secret_number) {
        Ordering::Less => println!("Too small!"),
        Ordering::Greater => println!("Too big!"),
        Ordering::Equal => println!("You win!"),
    }
}
```

重点是这一行:

```rust,ignore
let guess: u32 = guess.trim().parse().expect("Please type a number!");
```

**1. 遮蔽(shadowing)。** 程序里已经有叫 `guess` 的变量了(那个 `String`)。Rust 允许**用同一个名字再声明一个新变量**,新的把旧的“盖住”:从这一行起,`guess` 指新的 `u32`。好处:不必起 `guess_str` 和 `guess` 两个名字。这种“转换类型但沿用名字”的场景是遮蔽的典型用法(第 3 章 3.1 节)。

**2. `guess.trim()`**。等号右边的 `guess` 仍是旧的 `String`(右边先求值,再绑定新变量)。`trim()` 去掉首尾空白,**包括结尾的 `\n`(Windows 是 `\r\n`)**:用户输入 `5` 并按 Enter,`guess` 是 `"5\n"`,`trim()` 之后是 `"5"`。

**3. `.parse()`** 把字符串转成另一种类型。**转成什么类型,必须告诉编译器**,这就是为什么要写 `let guess: u32`:冒号后面是**类型标注**。`u32` 是无符号 32 位整数,对“小的正数”是不错的默认选择(第 3 章 3.2 节讲所有整数类型)。

**4. `parse` 会失败**(输入 `A👍%` 就没法变成数字),所以返回的也是 `Result`。这里仍用 `expect`:出错就崩溃。

**5. 类型推断连锁反应:** 因为 `guess` 是 `u32`,而 `guess.cmp(&secret_number)` 要求两边类型相同,编译器反过来推断 `secret_number` 也是 `u32`(而不是默认的 `i32`)。所以官方代码里 `secret_number` 没写类型,也能编译。

下面是 `parse` 的“严格”程度(`c02_parse_and_match` 步骤3,实测,目标类型 `u32`):

```text
  "42"          -> Ok(42)
  " 42 "        -> Err: invalid digit found in string
  "42\n"        -> Err: invalid digit found in string
  "+7"          -> Ok(7)
  "-5"          -> Err: invalid digit found in string
  ""            -> Err: cannot parse integer from empty string
  "abc"         -> Err: invalid digit found in string
  "4_2"         -> Err: invalid digit found in string
  "0x2A"        -> Err: invalid digit found in string
  "4294967295"  -> Ok(4294967295)
  "4294967296"  -> Err: number too large to fit in target type
```

规律:**前后空白、换行、下划线、`0x` 前缀都不认;`+` 可以;负号对无符号类型是 `invalid digit`;超出范围会报 `number too large`**。想解析十六进制用 `u32::from_str_radix("2A", 16)`。

> ⚠️ 坑:**漏掉 `trim()`** 是第一次写这个程序的头号错误:`"5\n".parse::<u32>()` 是 `Err`。
>
> ⚠️ 坑:不写类型标注,`parse` 不知道要变成什么,会得到(实测):
>
> ```rust,compile_fail,E0284
> fn main() {
>     let guess = "5".trim().parse().unwrap();
>     println!("{guess}");
> }
> ```
>
> ```text
> error[E0284]: type annotations needed
>  --> e0284.rs:2:9
>   |
> 2 |     let guess = "5".trim().parse().unwrap();
>   |         ^^^^^              ----- type must be known at this point
>   |
>   = note: cannot satisfy `<_ as FromStr>::Err == _`
> help: consider giving `guess` an explicit type
>   |
> 2 |     let guess: /* Type */ = "5".trim().parse().unwrap();
>   |              ++++++++++++
> ```
>
> 两种写法等价:`let guess: u32 = s.parse()...` 或者 **turbofish(涡轮鱼)** `s.parse::<u32>()...`(后者在方法链中间时常用,因为不用给变量加标注)。

> 🧠 对比:`parse::<u32>()` 对应 Swift 的 `UInt32(string)`(返回可选值)、Java 的 `Integer.parseInt`(抛异常)、Python 的 `int(s)`(抛异常)、Go 的 `strconv.ParseUint(s, 10, 32)`(返回 `(val, err)`)。Rust 返回 `Result`,**错误是个值**。

> ⚠️ 坑:`read_line` 的第一个参数写成 `&guess`(忘了 `mut`)。编译器会指出“types differ in mutability”(实测):
>
> ```text
> error[E0308]: mismatched types
>    --> e0308_refmut.rs:3:32
>     |
>   3 |     std::io::stdin().read_line(&guess).unwrap();
>     |                      --------- ^^^^^^ types differ in mutability
>     |                      |
>     |                      arguments to this method are incorrect
>     |
>     = note: expected mutable reference `&mut String`
>                        found reference `&String`
> ```
>
> 如果是变量本身没声明 `mut`(`let guess = String::new();`),则报 **E0596**(`cannot borrow `guess` as mutable, as it is not declared as mutable`),`help: consider changing this to be mutable`。

## 用循环允许多次猜测(Allowing Multiple Guesses with Looping)

`loop` 关键字创建一个**无限循环**。把“从提示到比较”的全部代码移进 `loop { ... }`(缩进再加 4 个空格):

```rust,no_run
use std::cmp::Ordering;
use std::io;

fn main() {
    println!("Guess the number!");
    let secret_number = 38_u32;

    loop {
        println!("Please input your guess.");

        let mut guess = String::new();

        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");

        let guess: u32 = guess.trim().parse().expect("Please type a number!");

        println!("You guessed: {guess}");

        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal => println!("You win!"),
        }
    }
}
```

现在程序会无限地问下去,用户退不出来(只能按 Ctrl-C)。顺带:输入非数字,`expect` 会让程序崩溃,这恰好是个“退出”的办法——但肯定不是想要的。

### 猜对后退出(Quitting After a Correct Guess)

在 `Ordering::Equal` 分支里加一个 `break`,跳出 `loop`。分支需要多条语句,所以用花括号:

```rust,ignore
Ordering::Equal => {
    println!("You win!");
    break;
}
```

`loop` 是程序 `main` 里的最后一件事,跳出它就等于程序结束。

### 处理无效输入(Handling Invalid Input)

为了让游戏**遇到非数字时忽略并继续**,把 `expect` 换成 `match`:

```rust,ignore
let guess: u32 = match guess.trim().parse() {
    Ok(num) => num,
    Err(_) => continue,
};
```

逐句看:`parse()` 返回 `Result<u32, ParseIntError>`,`match` 它的两种变体:

- **`Ok(num) => num`**:成功时,把里面的数字绑定到 `num`,整个 `match` 表达式的值就是 `num`,于是 `guess` 得到这个 `u32`
- **`Err(_) => continue`**:失败时,`_` 是**通配符**,“匹配任何值,我不关心里面是什么”(这里就是不管具体错误信息),然后 `continue` 立刻开始下一轮循环,回到提示输入

**`match` 两个分支的类型是怎么对上的?** 第一个分支的值是 `u32`;第二个是 `continue`,它的类型是特殊的 **`!`(never 类型)**——“这里永远不会产生值”,所以编译器认为它可以变成任何类型,和 `u32` 对得上(第 3 章 3.3 节细讲)。

删掉测试用的 `println!("The secret number is: ...")`,就是最终版。官方书的**最终清单**(`rand 0.9` 写法),也是 `lab-ext/src/bin/x02_guess_book.rs` 里 `book_game()` 的内容:

```rust,ignore
use std::cmp::Ordering;
use std::io;

use rand::Rng;

fn main() {
    println!("Guess the number!");

    let secret_number = rand::rng().random_range(1..=100);

    loop {
        println!("Please input your guess.");

        let mut guess = String::new();

        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");

        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };

        println!("You guessed: {guess}");

        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal => {
                println!("You win!");
                break;
            }
        }
    }
}
```

实测(`x02_guess_book`,管道输入 `seq 1 100`,秘密数字恰好是 47):

```text
$ seq 1 100 | cargo run -p lab-ext --bin x02_guess_book
Guess the number!
Please input your guess.
You guessed: 1
Too small!
...
Please input your guess.
You guessed: 46
Too small!
Please input your guess.
You guessed: 47
You win!
```

混进坏输入(`abc` 和空行被静默跳过):

```text
$ printf '50\nabc\n\n25\n' | cargo run -p lab-ext --bin x02_guess_book
Please input your guess.
You guessed: 50
Too big!
Please input your guess.
Please input your guess.
Please input your guess.
You guessed: 25
Too big!
Please input your guess.
(input ended)
```

(`abc`、空行那两轮只有提示,没有 “You guessed”,因为 `continue` 跳过了后面的代码。最后的 `(input ended)` 是 `x02_guess_book` 唯一比官方多的一行:管道读完后 `read_line` 返回 `Ok(0)`,官方版本会因此无限循环。)

## 完整代码逐行对照

| 行 | 代码 | 概念 | 本书哪里细讲 |
|---|---|---|---|
| 1 | `use std::cmp::Ordering;` | 引入枚举 | 第 7 章(模块) |
| 2 | `use std::io;` | 引入模块 | 第 7 章 |
| 4 | `use rand::Rng;` | 引入 trait,才能调它的方法 | 第 10 章(trait) |
| 6 | `fn main() {` | 入口 | 第 3 章 3.3 |
| 7 | `println!("...")` | 宏 | 第 3 章“格式化输出”、第 20 章 |
| 9 | `let secret_number = rand::rng().random_range(1..=100);` | 外部 crate;闭区间 `..=`;类型推断 | 第 3 章 3.2、第 14 章 |
| 11 | `loop {` | 无限循环 | 第 3 章 3.5 |
| 14 | `let mut guess = String::new();` | 可变变量;关联函数 | 第 3 章 3.1、第 5 章 |
| 16–18 | `io::stdin().read_line(&mut guess).expect(...)` | 方法链;可变引用;`Result` | 第 4 章(引用)、第 9 章 |
| 20 | `let guess: u32 = match guess.trim().parse() {` | 遮蔽;类型标注;`match` 表达式 | 第 3 章、第 6 章 |
| 21 | `Ok(num) => num,` | 匹配枚举变体并绑定 | 第 6 章、第 19 章 |
| 22 | `Err(_) => continue,` | 通配符;`continue` | 第 19 章、第 3 章 3.5 |
| 25 | `println!("You guessed: {guess}");` | 格式串内联变量 | 第 3 章“格式化输出” |
| 27 | `match guess.cmp(&secret_number) {` | `cmp` + `Ordering` | 第 6 章 |
| 28–29 | `Ordering::Less => ...` | 穷尽匹配 | 第 6 章 |
| 31–32 | `println!("You win!"); break;` | `break` 跳出循环 | 第 3 章 3.5 |

## 不依赖第三方库的版本,以及更进一步的改良

书里的最终版有几个不足,我在纯标准库版本 `c02_guess_game` 里一并补上:

1. **EOF 处理**:`read_line` 返回 `Ok(0)` 时退出,不要死循环
2. **范围检查**:`parse` 成功只说明“是个 `u32`”,不代表在 1 到 100 之间,`(1..=100).contains(&guess)` 检查
3. **提示错误原因**:`Err(e)` 里的 `e` 可以打印(`invalid digit found in string`),不要一律丢掉
4. **统计次数**:循环外面一个 `attempts`,用 `return Some(attempts)` 把结果还给调用者
5. **可测试**:把游戏逻辑抽进 `fn play(input: &mut impl BufRead, secret: u32, echo: bool) -> Option<u32>`,键盘(`Stdin`)和字节切片(`&[u8]`)都实现了 `BufRead`,所以同一份代码既能真玩,也能用脚本输入做自动化测试
6. **没有 `rand` 也要随机数**:用 `RandomState::new().hash_one(0_u8)` 取一个由系统随机播种的 64 位数,再取模映射到 1 到 100。**够玩,不要用它做安全相关的事**

实测输出(`cargo run -p lab --bin c02_guess_game`,脚本输入混了 `abc`、空行、`-3`、`101`):

```text
== 猜数字游戏 ==
[调试] 答案是 37
请输入你的猜测(1~100):
> 50
你猜的是:50
  太大了!
请输入你的猜测(1~100):
>   25
你猜的是:25
  太小了!
请输入你的猜测(1~100):
> abc
  这不是一个有效的非负整数(invalid digit found in string),再试一次。
请输入你的猜测(1~100):
> 
  这不是一个有效的非负整数(cannot parse integer from empty string),再试一次。
请输入你的猜测(1~100):
> -3
  这不是一个有效的非负整数(invalid digit found in string),再试一次。
请输入你的猜测(1~100):
> 101
  请输入 1 到 100 之间的数。
请输入你的猜测(1~100):
> 37
你猜的是:37
  你赢了!用了 3 次。
```

脚本里 `abc`、空行、`-3`、`101` 都不计入次数,所以 6 行输入里只有 3 次有效猜测。

`rand` 版本 `x02_guess_rand` 用二分法脚本玩家,**无论答案是几,最多 7 次必中**(区间每次减半:100 → 50 → 25 → 12 → 6 → 3 → 1,2⁷ = 128 > 100)。固定种子后可以复现(实测 `--seed 42`):

```text
$ cargo run -p lab-ext --bin x02_guess_rand -- --seed 42
[步骤1] 生成答案
  使用种子 42:每次运行答案都相同
  [调试] 答案是 14(交互模式下不会显示)
...
  14:你赢了!用了 7 次。
[步骤3] 顺便看看 rand 0.9 的其他常用 API
  掷骰子(1..=6)×5   : [3, 1, 1, 2, 1]
  random::<f64>()    : 0.6518(0.0 <= x < 1.0)
  random_bool(0.5)   : false
```

> 🛠️ 社区实践:**可复现的随机数**是写测试、复现 bug 的必备手段:`StdRng::seed_from_u64(42)`。注意:`rand` 不承诺同一个种子在**不同大版本**之间产生相同的序列,所以别把“答案是 14”写进长期保存的断言里。

> 🛠️ 社区实践:想让游戏更像真正的命令行工具,可以用 `clap` 解析参数(`--max 1000`、`--seed 42`),用 `rustyline` 提供行编辑和历史记录。后续章节(第 12、14 章)和 [x03](x03-community-crates.md) 会用到。

> 💡 小知识:`print!("请输入:")` 不换行,提示可能卡在缓冲区里不显示。需要在输入前立刻显示时,加上 `io::stdout().flush().unwrap();`(要 `use std::io::Write;`)。官方的 `println!` 版本回避了这个问题。

## 总结(Summary)

本章你已经见过:`let`、`mut`、`match`、方法、关联函数、外部 crate,以及 `Result`、`Ordering`、`loop`、`parse`、遮蔽、类型推断。后面的章节会把每一块都讲透:

- 变量、基本类型、函数、控制流 → [第 3 章](ch03-common-concepts.md)
- 所有权与引用(为什么是 `&mut guess`)→ [第 4 章](ch04-ownership.md)
- 枚举与 `match`(`Result`、`Ordering` 为什么是枚举)→ [第 6 章](ch06-enums-and-match.md)
- 错误处理(`expect`、`?`、`Result`)→ [第 9 章](ch09-error-handling.md)
- 包管理与 SemVer、feature → [第 14 章](ch14-cargo-and-crates-io.md)

## 速查表

| 想做什么 | 写法/关键字 | 见哪一节 |
|---|---|---|
| 读一行输入 | `io::stdin().read_line(&mut s)` | 接收用户输入 |
| 去掉首尾空白和换行 | `s.trim()` | 比较猜测与秘密数字 |
| 字符串转数字 | `s.parse::<u32>()` / `let n: u32 = s.parse()...` | 比较猜测与秘密数字 |
| 出错就崩溃并带消息 | `.expect("消息")` | 用 Result 处理潜在失败 |
| 出错就忽略、进入下一轮 | `Err(_) => continue` | 处理无效输入 |
| 比较两个值 | `a.cmp(&b)` → `Ordering` | 比较猜测与秘密数字 |
| 按结果分支 | `match x { A => ..., B => ... }` | 比较猜测与秘密数字 |
| 无限循环 / 跳出 / 跳过本轮 | `loop` / `break` / `continue` | 用循环允许多次猜测 |
| 加依赖 | `cargo add rand@0.9` | 使用 crate 增加功能 |
| 看依赖树 | `cargo tree` | 使用 crate 增加功能 |
| 随机数 | `rand::rng().random_range(1..=100)` | 生成随机数 |
| 可复现的随机数 | `StdRng::seed_from_u64(42)` | 不依赖第三方库的版本 |
| 闭区间 / 半开区间 | `1..=100` / `1..100` | 生成随机数 |
| 升级依赖 | `cargo update` / `cargo update -p rand` | 更新 crate |
| 禁止修改 `Cargo.lock` | `cargo build --locked` | 更新 crate |
| 本地生成并打开依赖文档 | `cargo doc --open` | 生成随机数 |
| 判断输入结束 | `read_line` 返回 `Ok(0)` | 接收用户输入 |
| 判断数在范围内 | `(1..=100).contains(&n)` | 不依赖第三方库的版本 |

## 常见编译错误

本章每个错误都是在本机用 `rustc 1.97.1` 实测的(路径名取自当时的临时文件)。

| 错误 | 含义 | 最小触发 | 修复 |
|---|---|---|---|
| `E0308` expected `&String`, found `&{integer}` | 拿 `String` 和数字比较 | `guess.cmp(&secret_number)`,`guess` 还是 `String` | `let guess: u32 = guess.trim().parse()...` |
| `E0308` types differ in mutability | 该传 `&mut` 却传了 `&` | `read_line(&guess)` | `read_line(&mut guess)` |
| `E0596` cannot borrow `guess` as mutable | 变量没声明 `mut` | `let guess = String::new(); read_line(&mut guess)` | `let mut guess = ...` |
| `E0284` type annotations needed | `parse` 不知道目标类型 | `let n = "5".parse().unwrap();` | `let n: u32 = ...` 或 `parse::<u32>()` |
| `E0004` non-exhaustive patterns | `match` 没覆盖全部情况 | 漏写 `Ordering::Equal` | 补上分支,或者 `_ =>` |
| `E0599` no method named `random_range` found for struct `ThreadRng` | trait 不在作用域 | 没写 `use rand::Rng;` | 加 `use rand::Rng;` |
| `warning: unused `Result` that must be used` | 忽略了 `Result` | 只写 `read_line(&mut guess);` | `.expect(...)` / `?` / `match` |

**E0308(`cmp`)**:

```text
error[E0308]: mismatched types
    --> e0308_cmp.rs:6:21
     |
   6 |     match guess.cmp(&secret_number) {
     |                 --- ^^^^^^^^^^^^^^ expected `&String`, found `&{integer}`
     |                 |
     |                 arguments to this method are incorrect
     |
     = note: expected reference `&String`
                found reference `&{integer}`
```

**E0596**:

```rust,compile_fail,E0596
fn main() {
    let guess = String::new();
    std::io::stdin().read_line(&mut guess).unwrap();
}
```

```text
error[E0596]: cannot borrow `guess` as mutable, as it is not declared as mutable
 --> e0596.rs:3:32
  |
3 |     std::io::stdin().read_line(&mut guess).unwrap();
  |                                ^^^^^^^^^^ cannot borrow as mutable
  |
help: consider changing this to be mutable
  |
2 |     let mut guess = String::new();
  |         +++
```

**E0004**:

```rust,compile_fail,E0004
use std::cmp::Ordering;

fn main() {
    let (a, b) = (1, 2);
    match a.cmp(&b) {
        Ordering::Less => println!("lt"),
        Ordering::Greater => println!("gt"),
    }
}
```

## 动手实验

1. **跟着书一步步建项目**:在 `/tmp` 下 `cargo new guessing_game`,按本章顺序敲 Listing 2-1 → 2-3 → 2-4 → 加 `loop` → 处理无效输入,每步 `cargo run`。到“比较”那一步,**亲眼看到 E0308**,再按提示修好
2. **读一行**:`cargo run -p lab --bin c02_read_line`,然后 `-- --interactive` 真的输入两行(试试按 Ctrl-D 提前结束,看 `n` 是不是 0)。依次做文件头“试着改改”的 1、2、3 条,逐一对上错误码
3. **parse 和 match**:`cargo run -p lab --bin c02_parse_and_match`。给 `PARSE_CASES` 加几个输入:`"1e3"`、`"٣"`(阿拉伯数字 3)、`"００７"`(全角数字),**先猜结果再运行**
4. **完整游戏**:`cargo run -p lab --bin c02_guess_game`(脚本)、`-- --secret 80`(换答案看分支)、`-- --interactive`(真玩)。把 `Err(e) => { ...; continue; }` 换成 `Err(_) => break`,观察遇到坏输入时行为变化
5. **rand 版**:`cargo run -p lab-ext --bin x02_guess_rand -- --seed 42`;换几个种子,验证“同种子同答案”;把 `use rand::Rng;` 注释掉,读 E0599
6. **官方清单**:`seq 1 100 | cargo run -p lab-ext --bin x02_guess_book`;再试 `printf '50\nabc\n\n25\n' | ...`;把 `Err(_) => continue` 改成 `Err(_) => break`
7. **改进游戏**:加一个“最多猜 7 次,猜不中就告诉答案”的限制(提示:`attempts` 计数,用 `if attempts >= 7 { ...; break }`);或让用户可以输入 `q` 退出(提示:在 `parse` 之前先 `if guess.trim() == "q" { break; }`)

## 自测题

1. 为什么 `read_line(&mut guess)` 要写 `&mut`,而不是 `&guess` 或 `guess`?

<details>
<summary>答案</summary>

`read_line` 要往字符串里**追加**内容,所以需要一个**可变引用**。写 `&guess` 是不可变引用,编译器会报 `E0308 types differ in mutability`;写 `guess` 是把所有权转移进去,调用之后你就用不了它了(第 4 章)。
</details>

2. `String::new()` 里的 `::` 和 `guess.trim()` 里的 `.` 有什么区别?

<details>
<summary>答案</summary>

`::` 访问类型(或模块)里的**关联函数/常量**,属于类型本身,不需要实例;`.` 在**实例**上调用**方法**,方法的第一个参数是 `self` / `&self` / `&mut self`。
</details>

3. `read_line` 返回的 `Ok(n)` 里的 `n` 是什么?读到 EOF 时返回什么?

<details>
<summary>答案</summary>

`n` 是**读入的字节数**(含结尾换行符)。EOF 时返回 `Ok(0)`,不是 `Err`。循环里读输入必须处理 `Ok(0)`,否则会死循环。
</details>

4. `rand = "0.9"` 的版本要求实际允许哪些版本?为什么 `Cargo.lock` 要提交?

<details>
<summary>答案</summary>

`"0.9"` 是 `^0.9` 的简写,允许 `>=0.9.0, <0.10.0`。`Cargo.lock` 记录**实际解析出的精确版本和校验和**,提交它能让所有人、所有 CI 机器构建出完全相同的依赖,不会因为依赖在新发布时悄悄变化而产生不同行为。
</details>

5. 为什么没写 `use rand::Rng;` 会报 `no method named `random_range``?

<details>
<summary>答案</summary>

`random_range` 是 trait `Rng` 的方法。Rust 规定:要用 trait 的方法,这个 trait 必须在作用域里(`use`)。编译器的 help 里会直接告诉你要加 `use rand::Rng;`。
</details>

6. `let guess: u32 = guess.trim().parse().expect(...)` 里,两个 `guess` 是什么关系?这叫什么?

<details>
<summary>答案</summary>

等号右边的 `guess` 是旧变量(`String`),左边是新声明的变量(`u32`),两者同名,新的**遮蔽**(shadow)旧的。好处是不用为“字符串形式”和“数字形式”起两个名字,并且遮蔽允许改变类型。
</details>

7. `match` 为什么必须覆盖所有 `Ordering` 的变体?如果以后给枚举加了一个新变体会怎样?

<details>
<summary>答案</summary>

Rust 要求 `match` **穷尽**所有可能的值,否则报 `E0004`。这样给自己定义的枚举新增变体时,所有没处理它的 `match` 都会编译失败(除非有 `_` 通配),不会悄悄漏掉。
</details>

8. `Err(_) => continue` 里 `_` 和 `continue` 各是什么意思?它的类型怎么能和 `Ok(num) => num` 对上?

<details>
<summary>答案</summary>

`_` 是通配符,匹配任何值并丢弃;`continue` 结束本轮循环、直接开始下一轮。`continue` 的类型是 `!`(never),它永远不会产生值,所以能被当作任何类型使用,和 `Ok(num) => num` 的 `u32` 对得上。
</details>

9. 为什么 `"5\n".parse::<u32>()` 失败,而 `"+7".parse::<u32>()` 成功?

<details>
<summary>答案</summary>

`parse` 对输入非常严格:任何空白(包括 `\n`)都是非法字符,所以要先 `trim()`。而 `+` 被接受为正号。(负号对无符号整数是非法的,会得到 `invalid digit found in string`。)
</details>

10. 为什么二分法最多 7 次能猜中 1 到 100?

<details>
<summary>答案</summary>

每猜一次,候选范围至少减半。7 次后最多能区分 2⁷ = 128 个候选,覆盖 1 到 100。
</details>

## 关键词索引

| 术语 | 说明 | 章节 |
|---|---|---|
| `&mut` | 可变引用 | 接收用户输入 |
| `::` | 路径/关联函数调用 | 用变量存储值 |
| `_`(通配符) | 匹配任何值并丢弃 | 处理无效输入 |
| `as_bytes()` | `&str` 转 `&[u8]`,可当 `BufRead` | `c02_read_line` |
| `BufRead` | 带缓冲的读取 trait | `c02_guess_game` |
| `break` / `continue` / `loop` | 循环控制 | 用循环允许多次猜测 |
| `cargo add` / `cargo update` / `cargo tree` | 依赖管理命令 | 使用 crate 增加功能 |
| `Cargo.lock` | 锁定精确版本 | 确保可重复构建 |
| `cmp` | 比较,返回 `Ordering` | 比较猜测与秘密数字 |
| `.contains(&x)` | 区间包含判断 | 不依赖第三方库的版本 |
| `.expect(msg)` | `Err` / `None` 时 panic | 用 Result 处理潜在失败 |
| `io::stdin()` | 标准输入句柄 | 接收用户输入 |
| `let` / `let mut` | 变量声明 | 用变量存储值 |
| `match` | 模式匹配表达式 | 比较猜测与秘密数字 |
| `Ok` / `Err` | `Result` 的两个变体 | 用 Result 处理潜在失败 |
| `Ordering` | `Less` / `Equal` / `Greater` | 比较猜测与秘密数字 |
| `parse` | 字符串转其他类型 | 比较猜测与秘密数字 |
| prelude | 自动导入的常用名字 | `use std::io;` 与 prelude |
| `rand::rng()` | 线程本地随机数发生器 | 生成随机数 |
| `random_range` | `Rng` trait 的方法 | 生成随机数 |
| `RandomState` | 标准库里随机播种的哈希状态 | 不依赖第三方库的版本 |
| `read_line` | 读一行,追加到 `String` | 接收用户输入 |
| `Result` | `Ok` / `Err` 枚举 | 用 Result 处理潜在失败 |
| SemVer | 语义化版本 | 使用 crate 增加功能 |
| `String::new()` | 新建空字符串 | 用变量存储值 |
| 遮蔽(shadowing) | 同名新变量覆盖旧变量 | 比较猜测与秘密数字 |
| `trim` | 去掉首尾空白 | 比较猜测与秘密数字 |
| turbofish `::<T>` | 在表达式里指定泛型参数 | 比较猜测与秘密数字 |
| `u32` | 无符号 32 位整数 | 比较猜测与秘密数字 |
| `use` | 引入名字到作用域 | `use std::io;` 与 prelude |

## 扩展阅读

官方:

- [The Book 第 2 章](https://doc.rust-lang.org/book/ch02-00-guessing-game-tutorial.html)
- [`std::io::Stdin::read_line`](https://doc.rust-lang.org/std/io/struct.Stdin.html#method.read_line)
- [`std::cmp::Ordering`](https://doc.rust-lang.org/std/cmp/enum.Ordering.html)
- [Cargo Book:Specifying Dependencies](https://doc.rust-lang.org/cargo/reference/specifying-dependencies.html)(版本要求的所有写法)
- [SemVer 规范](https://semver.org/lang/zh-CN/)

社区:

- [rand 0.9 文档](https://docs.rs/rand/0.9)、[The Rust Rand Book](https://rust-random.github.io/book/)
- [`std::hash::RandomState`](https://doc.rust-lang.org/std/hash/struct.RandomState.html)
- [`rustyline`](https://crates.io/crates/rustyline)(命令行行编辑)
- [`dialoguer`](https://crates.io/crates/dialoguer)(交互式提示)
- 本手册相关:[ch03 常见概念](ch03-common-concepts.md)、[ch09 错误处理](ch09-error-handling.md)、[x03 社区常用 crate](x03-community-crates.md)
