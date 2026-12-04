//! 密封 trait (sealed trait): 允许外部**使用**一个 trait，但不允许外部**实现**它。
//!
//! 运行: `cargo run -p lab --bin i12_sealed_traits`
//!
//! 观察输出:
//! - `== 1 ==`: 库作者在 crate 内部给 `Backend` 实现三种后端，调用方照常用泛型/`dyn`。
//! - `== 2 ==`: 密封的 typestate 标记 (`State: Sealed`): 状态集合是封闭的，
//!   以后加状态不算破坏性变更。
//! - `== 3 ==`: 另一种密封法: 方法签名里带一个外部说不出名字的类型 (sealed method)。
//! - `== 4 ==`: 密封 vs `#[non_exhaustive]` enum: 两种"保留未来扩展空间"手段。
//!
//! 本文件用 `mod library { ... }` 模拟"库 crate"，`main` 模拟"下游用户"。
//! 在真实项目里，`library` 就是你的 lib.rs，`main` 是别人的 crate。
//!
//! 试着改改:
//! 1. 在 `main` 前面加一段"下游"代码:
//!    `struct Mine; impl library::Backend for Mine { fn name.. fn store.. fn load.. }`
//!    报 E0277 `the trait bound `Mine: sealed::Sealed` is not satisfied`。
//!    再补一行 `impl library::sealed::Sealed for Mine {}` 试图破解: E0603 `module `sealed` is private`。
//! 2. 把 `library` 里的 `mod sealed` 改成 `pub mod sealed`: 上面第二步的破解就成功了，密封失效。
//!    **密封靠的是私有性**，不是魔法。
//! 3. 在 `Backend` 里新增一个无默认实现的方法 `fn flush(&self);`:
//!    E0046 `not all trait items implemented, missing: `flush``，只在库内三个 impl 处报错，
//!    补完即可，下游代码一行不用改。对比: 不密封的 trait 加方法，所有下游实现者都会 E0046。
//! 4. 下游试图实现 `Plugin`: 只写 `run` 会 E0046 (缺 `seal`);
//!    写出 `fn seal(&self, _: library::Token)` 会 E0603 `struct import `Token` is private`:
//!    下游没法说出参数类型的名字，所以无法实现。
//! 5. `#[non_exhaustive]` 在同一个 crate 内不生效 (第 4 节去掉 `_ =>` 照样编译);
//!    要看到 E0004 `non-exhaustive patterns`，需要把 `library` 拆成独立 crate，见 x01 §16。

mod library {
    // ---- 1. 私有超 trait 密封 -------------------------------------------------

    /// 这个模块是私有的 (没有 pub)，下游 crate 无法**命名**其中的 `Sealed`，
    /// 也就无法为自己的类型实现它，进而无法实现 `Backend`。
    mod sealed {
        pub trait Sealed {}
    }

    /// 公开 trait，但超 trait 是私有模块里的。
    /// 注意 `Sealed` 本身是 `pub trait`(否则会触发 private-in-public 的错误/警告)，
    /// 只是它所在的**模块**不可达。
    pub trait Backend: sealed::Sealed {
        fn name(&self) -> &'static str;
        fn store(&mut self, key: &str, value: &str);
        fn load(&self, key: &str) -> Option<String>;
    }

    #[derive(Default)]
    pub struct Memory(Vec<(String, String)>);
    #[derive(Default)]
    pub struct Sorted(std::collections::BTreeMap<String, String>);
    pub struct Null;

    impl sealed::Sealed for Memory {}
    impl sealed::Sealed for Sorted {}
    impl sealed::Sealed for Null {}

    impl Backend for Memory {
        fn name(&self) -> &'static str {
            "memory"
        }
        fn store(&mut self, key: &str, value: &str) {
            self.0.push((key.into(), value.into()));
        }
        fn load(&self, key: &str) -> Option<String> {
            // 后写入的覆盖先写入的
            self.0
                .iter()
                .rev()
                .find(|(k, _)| k == key)
                .map(|(_, v)| v.clone())
        }
    }

    impl Backend for Sorted {
        fn name(&self) -> &'static str {
            "sorted"
        }
        fn store(&mut self, key: &str, value: &str) {
            self.0.insert(key.into(), value.into());
        }
        fn load(&self, key: &str) -> Option<String> {
            self.0.get(key).cloned()
        }
    }

    impl Backend for Null {
        fn name(&self) -> &'static str {
            "null"
        }
        fn store(&mut self, _: &str, _: &str) {}
        fn load(&self, _: &str) -> Option<String> {
            None
        }
    }

    /// 泛型函数接受任意 Backend，下游可以随便调用。
    pub fn roundtrip<B: Backend>(b: &mut B) -> Option<String> {
        b.store("k", "v1");
        b.store("k", "v2");
        b.load("k")
    }

    // ---- 2. 密封的 typestate 标记 --------------------------------------------

    mod state_sealed {
        pub trait Sealed {}
    }

    /// 状态标记 trait 也应该密封: 只有库自己定义的状态才合法。
    pub trait State: state_sealed::Sealed {
        const LABEL: &'static str;
    }

    pub struct Closed;
    pub struct Open;
    impl state_sealed::Sealed for Closed {}
    impl state_sealed::Sealed for Open {}
    impl State for Closed {
        const LABEL: &'static str = "closed";
    }
    impl State for Open {
        const LABEL: &'static str = "open";
    }

    pub struct Door<S: State> {
        opened_times: u32,
        _s: std::marker::PhantomData<S>,
    }

    impl Door<Closed> {
        pub fn new() -> Self {
            Door {
                opened_times: 0,
                _s: std::marker::PhantomData,
            }
        }
        pub fn open(self) -> Door<Open> {
            Door {
                opened_times: self.opened_times + 1,
                _s: std::marker::PhantomData,
            }
        }
    }

    impl Door<Open> {
        pub fn close(self) -> Door<Closed> {
            Door {
                opened_times: self.opened_times,
                _s: std::marker::PhantomData,
            }
        }
    }

    impl<S: State> Door<S> {
        pub fn describe(&self) -> String {
            format!("door is {} (opened {} times)", S::LABEL, self.opened_times)
        }
    }

    // ---- 3. sealed method: 方法参数里放一个下游"说不出名字"的类型 --------------

    /// `Token` 是 pub 的，但它在**私有模块**里: 下游看得见这个类型 (出现在报错里)，
    /// 却没法写出它的路径，于是无法写出 `fn seal(&self, _: Token)` 这样的签名，
    /// 也就无法实现这个必须实现的方法。
    mod token {
        pub struct Token(pub(super) ());
    }
    use token::Token;

    pub trait Plugin {
        fn run(&self) -> String;
        #[doc(hidden)]
        fn seal(&self, _: Token);
    }

    pub struct Builtin;
    impl Plugin for Builtin {
        fn run(&self) -> String {
            "builtin plugin".into()
        }
        fn seal(&self, _: Token) {}
    }

    pub fn run_plugin(p: &dyn Plugin) -> String {
        // 库自己能造 Token，所以能调用
        p.seal(Token(()));
        p.run()
    }

    // ---- 4. non_exhaustive ---------------------------------------------------

    /// 下游 `match` 必须带通配分支，所以库将来加变体不是破坏性变更。
    #[derive(Debug, Clone, Copy)]
    #[non_exhaustive]
    pub enum Mode {
        Fast,
        Safe,
    }

    impl Mode {
        pub fn all() -> [Mode; 2] {
            [Mode::Fast, Mode::Safe]
        }
    }

    // 库内部 match 可以不写通配 (同一 crate 内 non_exhaustive 不生效)，加变体时编译器会提醒你补全。
    pub fn speed(m: Mode) -> u32 {
        match m {
            Mode::Fast => 100,
            Mode::Safe => 10,
        }
    }
}

use library::{Backend, Door, Memory, Mode, Null, Sorted, State};

fn use_dyn(backends: &mut [Box<dyn Backend>]) {
    // dyn Backend 当然可用: 密封不影响 dyn 兼容性
    for b in backends.iter_mut() {
        b.store("lang", "rust");
        println!("  [{}] lang = {:?}", b.name(), b.load("lang"));
    }
}

fn describe_state<S: State>(_: &Door<S>) -> &'static str {
    S::LABEL
}

fn main() {
    println!("== 1. 私有超 trait 密封 ==");
    println!(
        "  roundtrip(Memory) = {:?}",
        library::roundtrip(&mut Memory::default())
    );
    println!(
        "  roundtrip(Sorted) = {:?}",
        library::roundtrip(&mut Sorted::default())
    );
    println!("  roundtrip(Null)   = {:?}", library::roundtrip(&mut Null));
    let mut all: Vec<Box<dyn Backend>> = vec![
        Box::new(Memory::default()),
        Box::new(Sorted::default()),
        Box::new(Null),
    ];
    use_dyn(&mut all);

    println!("\n== 2. 密封的 typestate ==");
    let door = Door::new();
    println!("  {}", door.describe());
    let door = door.open();
    println!("  {} / label={}", door.describe(), describe_state(&door));
    let door = door.close().open().close();
    println!("  {}", door.describe());
    // door.close();  // E0599: Door<Closed> 上没有 close()

    println!("\n== 3. sealed method ==");
    println!("  {}", library::run_plugin(&library::Builtin));

    println!("\n== 4. non_exhaustive ==");
    for m in Mode::all() {
        // 下游(别的 crate)必须写 `_ =>`; 这里同 crate 所以可以省，但习惯上仍写上以示范
        #[allow(unreachable_patterns)]
        let label = match m {
            Mode::Fast => "fast",
            Mode::Safe => "safe",
            _ => "unknown (future variant)",
        };
        println!("  {m:?} -> {label}, speed={}", library::speed(m));
    }
}
