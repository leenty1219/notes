# 术语表（Glossary）

按英文术语的字母顺序排列。格式是 `中文(English)：一句话定义。见 [章节](文件)`。遇到不熟的词，先在这里找，再翻到对应章节看例子。

## A

- 原子引用计数(Arc)：多线程共享所有权的智能指针，引用计数用原子操作维护。见 [ch16 并发](ch16-concurrency.md)
- 关联常量(Associated const)：挂在类型或 trait 上的常量，写在 `impl` 块中。见 [ch05 §5.3](ch05-structs.md)
- 关联函数(Associated function)：没有 `self` 参数的函数，用 `Type::f()` 调用。见 [ch05 §5.3](ch05-structs.md)
- 关联类型(Associated type)：trait 中声明的类型占位，由实现者指定，如 `Iterator::Item`。见 [ch10-traits](ch10-traits.md)
- 异步(async)：生成惰性 future 的语法，配合 `.await` 使用。见 [ch17 异步](ch17-async.md)
- 原子类型(Atomic)：可以无锁地读写一个机器字的类型，如 `AtomicUsize`。见 [ch16 原子类型](ch16-concurrency.md)
- 属性(Attribute)：写在 `#[...]` 中给编译器的标记，如 `derive`、`cfg`、`test`。见 [ch20 §20.5](ch20-advanced-features.md)
- 自动 trait(Auto trait)：编译器按类型结构自动实现的 trait，如 `Send`、`Sync`、`Unpin`。见 [ch16 §16.4](ch16-concurrency.md)

## B

- 毯子实现(Blanket impl)：对满足约束的所有类型一次性实现 trait，如 `impl<T: Display> ToString for T`。见 [ch10-traits](ch10-traits.md)
- 借用(Borrow)：通过引用临时使用一个值，不转移所有权。见 [ch04 §4.2](ch04-ownership.md)
- 借用检查器(Borrow checker)：编译器中检查引用是否合法的那部分。见 [ch04 §4.2](ch04-ownership.md)
- 约束(Bound)：限制泛型参数必须实现的 trait，如 `T: Display`。见 [ch10-traits](ch10-traits.md)
- 堆指针(Box)：把值放到堆上并独占它的智能指针，写作 `Box<T>`。见 [ch15 §15.1](ch15-smart-pointers.md)
- 字节串(Byte string)：`b"..."` 字面量，类型是 `&[u8; N]`。见 [ch08 §8.2.7](ch08-collections.md)

## C

- 包管理工具(Cargo)：Rust 的构建与包管理工具，读取 `Cargo.toml`。见 [ch01 §1.3](ch01-getting-started.md)
- 单元格(Cell)：只能整体 `get` / `set` 的内部可变性容器，适合小的 `Copy` 值。见 [ch15 §15.5](ch15-smart-pointers.md)
- 条件编译(Cfg)：根据条件决定某段代码是否参与编译，如 `#[cfg(test)]`。见 [ch14](ch14-cargo-and-crates-io.md)
- 代码检查工具(Clippy)：官方 lint 工具，检查常见错误和风格问题。见 [x04 §6](x04-toolchain-and-workflow.md)
- 克隆(Clone)：通过 `Clone` trait 显式复制一个值，堆上的数据会分配新内存。见 [ch04 §4.1](ch04-ownership.md)
- 闭包(Closure)：可以捕获外部变量的匿名函数，写作 `|x| x + 1`。见 [ch13 §13.1](ch13-closures-iterators.md)
- 强制转换(Coercion)：编译器在特定位置自动做的类型转换，如 `&String` 到 `&str`。见 [ch15 §15.2](ch15-smart-pointers.md)
- 一致性(Coherence)：保证同一 trait 对同一类型只有一个实现的规则，孤儿规则是其中一部分。见 [ch10-traits](ch10-traits.md)
- 并发(Concurrency)：多个任务交替推进，不一定同时运行。见 [ch17 §17.0](ch17-async.md)
- 常量(Const)：编译期确定、每次使用时内联的值，必须写类型。见 [ch03 §3.1](ch03-common-concepts.md)
- 编译期函数(Const fn)：可以在常量上下文中调用的函数。见 [ch20 §20.4](ch20-advanced-features.md)
- 常量泛型(Const generic)：参数是编译期的值而不是类型，如 `[T; N]` 中的 `N`。见 [ch10-generics](ch10-generics.md)
- 按位复制(Copy)：赋值时按位复制、原变量仍可用的 trait，不能用于实现了 `Drop` 的类型。见 [ch04 §4.1](ch04-ownership.md)
- 写时克隆(Cow)：要么借用、要么拥有的值，需要修改时才分配内存。见 [ch08 §8.2.10](ch08-collections.md)
- 包的编译单元(Crate)：编译的最小单位，可以是库或可执行程序。见 [ch07 §7.1](ch07-modules-and-packages.md)

## D

- 数据竞争(Data race)：两个线程同时访问同一块内存，其中至少一个是写，且没有同步。Rust 的类型系统阻止它。见 [ch16 §16.4](ch16-concurrency.md)
- 调试打印宏(dbg!)：把表达式的值打印到 stderr 并返回该值。见 [ch03 §3.4](ch03-common-concepts.md)
- 死锁(Deadlock)：多个线程互相等待对方持有的锁，程序卡住。见 [ch16 §16.3](ch16-concurrency.md)
- 解引用(Deref)：`Deref` trait，让类型支持 `*` 和自动解引用。见 [ch15 §15.2](ch15-smart-pointers.md)
- 解引用强制转换(Deref coercion)：`&Box<T>` 自动变成 `&T` 这类转换。见 [ch15 §15.2](ch15-smart-pointers.md)
- 派生(Derive)：`#[derive(...)]` 自动生成 trait 实现。见 [ch05 §5.2](ch05-structs.md)
- 解构(Destructuring)：用模式把结构体、元组等拆成各个部分。见 [ch19 §19.3](ch19-patterns.md)
- 文档测试(Doc test)：写在 `///` 或 `//!` 文档注释中的代码，`cargo test` 会编译并运行它。见 [ch14 文档注释](ch14-cargo-and-crates-io.md)
- 析构(Drop)：值离开作用域时自动调用的清理代码，`Drop` trait。见 [ch04 补充](ch04-ownership.md)、[ch15 §15.3](ch15-smart-pointers.md)
- 动态大小类型(DST)：编译期大小未知的类型，如 `str`、`[T]`、`dyn Trait`。见 [ch20 §20.3](ch20-advanced-features.md)
- dyn 兼容性(dyn compatibility)：一个 trait 能否做成 trait 对象，旧称对象安全(object safety)。见 [ch10-traits](ch10-traits.md)
- 动态分派(Dynamic dispatch)：运行期通过虚表找到要调用的方法，`dyn Trait` 使用它。见 [ch10-generics 静态分发与动态分发](ch10-generics.md)

## E

- 版次(Edition)：2015、2018、2021、2024 等语言版本，在 `Cargo.toml` 的 `edition` 字段中指定。见 [x07](x07-editions-and-new-features.md)
- 生命周期省略(Elision)：不写生命周期时，编译器按三条规则自动补上。见 [ch10-lifetimes](ch10-lifetimes.md)
- 枚举(Enum)：一个类型的若干互斥变体，变体可以携带数据。见 [ch06 §6.1](ch06-enums-and-match.md)
- 错误传播(Error propagation)：用 `?` 把错误原样返回给调用方。见 [ch09 §9.2.5](ch09-error-handling.md)
- 执行器(Executor)：负责轮询 future 直到完成的运行时组件，如 tokio 的运行时。见 [ch17](ch17-async.md)
- 表达式(Expression)：会产生值的代码，`if`、`match` 和代码块都是表达式。见 [ch03 §3.3](ch03-common-concepts.md)

## F

- 胖指针(Fat pointer)：同时保存地址和元数据（长度或虚表）的指针，如 `&[T]`、`&dyn Trait`。见 [ch15 §15.1](ch15-smart-pointers.md)
- 特性(Feature)：Cargo 中可选启用的功能开关，写在 `[features]` 表中。见 [ch14](ch14-cargo-and-crates-io.md)
- 外部函数接口(FFI)：Rust 与 C 等语言互相调用的机制。见 [ch20 §20.1](ch20-advanced-features.md)
- 闭包调用 trait(Fn、FnMut、FnOnce)：分别是只读调用、可修改、只能调用一次。见 [ch13 §13.1.4](ch13-closures-iterators.md)
- 异步计算(Future)：表示一个可能还没完成的异步计算，被 `poll` 时返回 `Ready` 或 `Pending`。见 [ch17 §17.1](ch17-async.md)

## G

- GAT(泛型关联类型)：关联类型可以带自己的泛型参数或生命周期。见 [ch10-traits](ch10-traits.md)
- 泛型(Generic)：对类型参数化的代码，编译时为每个具体类型生成一份。见 [ch10-generics](ch10-generics.md)
- 守卫(Guard)：离开作用域时释放资源的值，如 `MutexGuard`。见 [ch04 补充](ch04-ownership.md)、[ch16 §16.3](ch16-concurrency.md)

## H

- 哈希(Hash)：把值映射成固定长度数字的 trait，`HashMap` 的键需要它。见 [ch08](ch08-collections.md)
- 高阶 trait 约束(HRTB)：`for<'a>` 形式，要求约束对任意生命周期都成立。见 [ch10-lifetimes](ch10-lifetimes.md)
- 卫生性(Hygiene)：宏内部声明的局部变量与调用处的同名变量互不干扰。见 [ch20-macros](ch20-macros.md)

## I

- 不可变(Immutable)：变量默认的状态，绑定后不能再修改，除非写 `mut`。见 [ch03 §3.1](ch03-common-concepts.md)
- 不透明类型(impl Trait)：不写具体类型名的写法。参数位置是泛型的简写，返回位置是不透明类型。见 [ch10-traits](ch10-traits.md)
- 内部可变性(Interior mutability)：通过共享引用 `&T` 修改数据，如 `Cell`、`RefCell`、`Mutex`。见 [ch15 §15.5](ch15-smart-pointers.md)
- 可迭代(IntoIterator)：能转换成迭代器的类型，`for` 循环使用它。见 [ch13 §13.2.7](ch13-closures-iterators.md)
- 迭代器(Iterator)：实现了 `next` 方法、惰性产生元素的类型。见 [ch13 §13.2](ch13-closures-iterators.md)

## L

- let else 语法(let else)：模式不匹配时执行 else 分支，else 必须发散。见 [ch06 §6.3](ch06-enums-and-match.md)
- let 链(Let chains)：在 `if` 条件中用 `&&` 连接多个 `let`，edition 2024 中 1.88 起稳定。见 [ch19 §19.5](ch19-patterns.md)
- 生命周期(Lifetime)：引用有效的代码区间，写作 `'a`。见 [ch10-lifetimes](ch10-lifetimes.md)
- 检查规则(lint)：编译器或 clippy 的检查规则，可以用 `allow`、`warn`、`deny` 调整级别。见 [x04 §6](x04-toolchain-and-workflow.md)
- 链接时优化(LTO)：跨 crate 的优化，在发布配置中设置。见 [ch14 §14.1](ch14-cargo-and-crates-io.md)

## M

- 声明宏(macro_rules!)：基于模式匹配展开的宏。见 [ch20-macros](ch20-macros.md)
- 默认绑定模式(Match ergonomics)：对引用做模式匹配时自动解引用。见 [ch19 §19.4](ch19-patterns.md)
- 模块(Module)：用 `mod` 划分的命名空间，控制可见性。见 [ch07 §7.2](ch07-modules-and-packages.md)
- 单态化(Monomorphization)：编译器为每个具体类型生成一份代码。见 [ch10-generics](ch10-generics.md)
- 移动(Move)：所有权从一个变量转移到另一个，原变量失效。见 [ch04 §4.1](ch04-ownership.md)
- 最低支持版本(MSRV)：项目承诺支持的最低 Rust 版本，写在 `rust-version` 字段中。见 [x07](x07-editions-and-new-features.md)
- 可变借用(Mutable borrow)：`&mut T`，同一时间只能存在一个。见 [ch04 §4.2](ch04-ownership.md)
- 互斥锁(Mutex)：同一时间只允许一个线程访问被保护数据的锁。见 [ch16 §16.3](ch16-concurrency.md)

## N

- never 类型(!)：表示永不返回的类型。见 [ch03 §3.3](ch03-common-concepts.md)
- 新类型(Newtype)：用单字段元组结构体包装已有类型，用于区分语义或绕过孤儿规则。见 [ch05](ch05-structs.md)、[ch20 §20.2](ch20-advanced-features.md)
- 空位优化(Niche optimization)：利用无效位模式，让 `Option<&T>` 与 `&T` 一样大。见 [ch06 §6.1](ch06-enums-and-match.md)
- NLL(非词法生命周期)：引用的生命周期只持续到最后一次使用为止。见 [ch04 §4.2](ch04-ownership.md)

## O

- 选项(Option)：表示值可能不存在的枚举，`Some(T)` 或 `None`。见 [ch06 §6.1](ch06-enums-and-match.md)
- 孤儿规则(Orphan rule)：只能给本 crate 定义的类型或 trait 实现外部 trait。见 [ch10-traits](ch10-traits.md)
- 溢出(Overflow)：整数超出类型范围。debug 构建 panic，release 构建回绕。见 [ch03 §3.2](ch03-common-concepts.md)
- 所有权(Ownership)：每个值有唯一所有者，所有者离开作用域时值被丢弃。见 [ch04 §4.1](ch04-ownership.md)

## P

- 恐慌(Panic)：不可恢复的错误，展开栈并结束当前线程或程序。见 [ch09 §9.1](ch09-error-handling.md)
- 模式(Pattern)：用来匹配和解构值的语法。见 [ch19](ch19-patterns.md)
- 占位类型(PhantomData)：占位字段，声明一个没有直接用到的类型参数。见 [ch10-generics](ch10-generics.md)
- 固定(Pin)：保证值在内存中不被移动，常用于 future 和自引用结构。见 [ch17 §17.5](ch17-async.md)
- 预导入(Prelude)：每个模块自动引入的名字，如 `Option`、`Vec`。见 [x02 §0](x02-std-tour.md)
- 基本类型(Primitive type)：`i32`、`bool`、`char` 等内建类型。见 [ch03 §3.2](ch03-common-concepts.md)
- 过程宏(Procedural macro)：用 Rust 代码生成代码的宏，必须放在独立 crate 中。见 [ch20-macros](ch20-macros.md)

## R

- 资源获取即初始化(RAII)：把资源的释放绑定到值的析构上。见 [ch04 补充](ch04-ownership.md)、[ch15 §15.3](ch15-smart-pointers.md)
- 裸指针(Raw pointer)：`*const T` 与 `*mut T`，不受借用检查，解引用需要 `unsafe`。见 [ch20 §20.1](ch20-advanced-features.md)
- 引用计数指针(Rc)：单线程共享所有权的智能指针。见 [ch15 §15.4](ch15-smart-pointers.md)
- 运行期借用检查(RefCell)：运行期检查借用规则的内部可变性容器。见 [ch15 §15.5](ch15-smart-pointers.md)
- 引用(Reference)：`&T` 或 `&mut T`，借用值而不拥有它。见 [ch04 §4.2](ch04-ownership.md)
- 可反驳模式(Refutable pattern)：可能匹配失败的模式，如 `Some(x)`。见 [ch19 §19.2](ch19-patterns.md)
- 内存布局(repr)：`#[repr(...)]` 指定类型的内存布局，如 `repr(C)`。见 [ch05 补充](ch05-structs.md)
- 结果(Result)：表示成功或失败的枚举，`Ok(T)` 或 `Err(E)`。见 [ch09 §9.2](ch09-error-handling.md)

## S

- 发送(Send)：类型可以安全地移动到另一个线程的 auto trait。见 [ch16 §16.4](ch16-concurrency.md)
- 遮蔽(Shadowing)：用同名 `let` 声明新变量，旧变量被隐藏。见 [ch03 §3.1](ch03-common-concepts.md)
- 编译期已知大小(Sized)：大小在编译期已知的类型，泛型参数默认带这个约束。见 [ch20 §20.3](ch20-advanced-features.md)
- 切片(Slice)：对一段连续元素的借用，如 `&[T]` 和 `&str`。见 [ch04 §4.3](ch04-ownership.md)
- 智能指针(Smart pointer)：拥有数据并附加额外行为的指针类型，如 `Box`、`Rc`。见 [ch15 §15.0](ch15-smart-pointers.md)
- 全局静态变量(static)：有固定地址的全局变量。见 [ch03 §3.1](ch03-common-concepts.md)
- 静态分发(Static dispatch)：编译期确定调用哪个方法，泛型使用它。见 [ch10-generics](ch10-generics.md)
- 静态生命周期('static)：表示整个程序运行期间都有效，如字符串字面量。见 [ch10-lifetimes](ch10-lifetimes.md)
- 流(Stream)：异步的迭代器，逐个异步产生元素。见 [ch17 §17.4](ch17-async.md)
- 结构体(Struct)：把多个字段组合成一个类型。见 [ch05 §5.1](ch05-structs.md)
- 超 trait(Supertrait)：一个 trait 依赖另一个 trait，写作 `trait B: A`。见 [ch10-traits](ch10-traits.md)
- 同步(Sync)：类型的 `&T` 可以安全地被多个线程共享的 auto trait。见 [ch16 §16.4](ch16-concurrency.md)

## T

- 线程(Thread)：操作系统调度的执行单元，`thread::spawn` 创建。见 [ch16 §16.1](ch16-concurrency.md)
- trait(特征)：一组方法签名，类型通过 `impl` 实现它。见 [ch10-traits](ch10-traits.md)
- trait 对象(Trait object)：`dyn Trait` 形式的值，运行期动态分派。见 [ch18 §18.2](ch18-oop.md)
- 元组(Tuple)：固定数量、类型可以不同的值组合，如 `(i32, char)`。见 [ch03 §3.2](ch03-common-concepts.md)
- 类型参数指定(turbofish)：`::<>` 语法，显式指定函数或方法的类型参数，如 `parse::<i32>()`。见 [ch10-generics](ch10-generics.md)
- 类型别名(Type alias)：`type A = B;`，只换名字，不创建新类型。见 [ch20 §20.3](ch20-advanced-features.md)
- 类型状态(Typestate)：用类型表示对象的状态，让非法状态无法编译。见 [ch18 §18.3](ch18-oop.md)

## U

- 联合体(Union)：多个字段共享同一块内存，读取字段需要 `unsafe`。见 [ch20 §20.1](ch20-advanced-features.md)
- 可移动(Unpin)：可以安全移动的类型的 auto trait，与 `Pin` 相对。见 [ch17 §17.5](ch17-async.md)
- 不安全(unsafe)：允许执行编译器无法验证安全性的操作的代码块或函数。见 [ch20 §20.1](ch20-advanced-features.md)
- 展开(Unwinding)：panic 时沿调用栈逐层释放值。见 [ch09 §9.1.3](ch09-error-handling.md)
- 向上转型(Upcasting)：把 `dyn Sub` 转换成 `dyn Super`，即 trait upcasting。见 [ch18 §18.2](ch18-oop.md)

## V

- 型变(Variance)：生命周期参数在子类型关系中的协变、逆变或不变。见 [ch10-lifetimes](ch10-lifetimes.md)
- 变体(Variant)：枚举中的一个分支。见 [ch06 §6.1](ch06-enums-and-match.md)
- 动态数组(Vec)：堆上可增长的数组，写作 `Vec<T>`。见 [ch08 §8.1](ch08-collections.md)

## W

- 弱引用(Weak)：不增加强引用计数的指针，用于打破引用循环。见 [ch15 §15.6](ch15-smart-pointers.md)
- where 子句(Where clause)：把约束写在签名之后。见 [ch10-traits](ch10-traits.md)
- 工作空间(Workspace)：一个 `Cargo.lock` 和一个 `target/` 管理多个包。见 [ch14](ch14-cargo-and-crates-io.md)
