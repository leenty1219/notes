//! `Deref` 的正确用法 (智能指针 / 只读视图) 与"用 Deref 假装继承"的陷阱，以及正经的委托写法。
//!
//! 运行: `cargo run -p lab --bin i19_deref_newtype`
//!
//! 观察输出:
//! - `== 1 ==` 好的 Deref: 自己写一个 `MyBox<T>`，对 `&MyBox<String>` 调 `&str` 的方法 (deref 强制转换)。
//! - `== 2 ==` 陷阱 A: `Dog(Animal)` + `Deref<Target = Animal>`: 方法"继承"了，但没有多态:
//!   `Animal::describe` 里调用的永远是 `Animal::name`，不会走到 `Dog` 的版本。
//! - `== 3 ==` 陷阱 B: 泛型约束不认 Deref: `fn f<T: Named>(t: &T)` 不接受 `Dog`。
//! - `== 4 ==` 陷阱 C: `DerefMut` 破坏不变量: `Sorted(Vec)` 被 `.push` 后不再有序。
//! - `== 5 ==` 正确做法 (1): 显式转发方法 + `AsRef`; (2): 组合 + trait; (3): 宏/ `delegate` 类 crate。
//!
//! 试着改改:
//! 1. 取消 `section_trap_b` 里 `describe_via_generic(&dog)` 那行的注释:
//!    E0277 `the trait bound `Dog: Named` is not satisfied`。Deref 只影响方法调用和 `&T -> &U` 强制转换，
//!    不影响 trait 约束检查。
//! 2. 在 `section_trap_c` 里把 `impl DerefMut for Sorted` 删掉: `s.reverse()` 报 E0596
//!    cannot borrow data in dereference of `Sorted` as mutable。再把"安全"的 `insert` 方法保留，
//!    这才是正确的 API: 只暴露保持不变量的写操作。
//! 3. 在 `section_trap_a` 里删掉 `Puppy` 的固有方法 `name`: `p.name()` 回到 Animal 的版本，输出变成 `Max`
//!    (有固有方法时它优先于 Deref 目标的同名方法; 但 `describe` 里的调用永远是 Animal 的)。
//! 4. 在 `MyBox` 里去掉 `impl<T> Deref`: `*b`、`b.len()` 全部报错 E0614 / E0599。

use std::fmt;
use std::ops::{Deref, DerefMut};

// ---------------------------------------------------------------------------
// 1. 好的 Deref: 智能指针
// ---------------------------------------------------------------------------

struct MyBox<T>(T);

impl<T> MyBox<T> {
    // 注意: 智能指针不应有固有方法 (C-SMART-PTR)，因为会遮住目标类型的同名方法。
    // 所以 `new` 是关联函数 (没有 self)，OK。
    fn new(t: T) -> Self {
        MyBox(t)
    }
}

impl<T> Deref for MyBox<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}

fn shout(s: &str) -> String {
    s.to_uppercase()
}

fn section_good() {
    println!("== 1. 好的 Deref: 智能指针 ==");
    let b = MyBox::new(String::from("rust"));
    // `*b` 等于 `*Deref::deref(&b)`
    println!("  *b = {:?}", *b);
    // 方法调用自动解引用: MyBox<String> -> String -> str
    println!(
        "  b.len() = {}, b.to_uppercase() = {}",
        b.len(),
        b.to_uppercase()
    );
    // 参数位置的 deref 强制转换: &MyBox<String> -> &String -> &str
    println!("  shout(&b) = {}", shout(&b));
}

// ---------------------------------------------------------------------------
// 2. 陷阱 A: 假继承
// ---------------------------------------------------------------------------

struct Animal {
    name: String,
}

impl Animal {
    fn name(&self) -> String {
        self.name.clone()
    }
    fn describe(&self) -> String {
        // 这里的 `self.name()` 静态绑定到 Animal::name，没有虚函数
        format!("I am {}", self.name())
    }
}

struct Dog {
    animal: Animal,
}

// 反模式: 用 Deref 模拟 "Dog extends Animal"
impl Deref for Dog {
    type Target = Animal;
    fn deref(&self) -> &Animal {
        &self.animal
    }
}

impl Dog {
    fn bark(&self) -> &'static str {
        "woof"
    }
}

fn section_trap_a() {
    println!("\n== 2. 陷阱 A: 方法能调，但没有多态 ==");
    let dog = Dog {
        animal: Animal { name: "Rex".into() },
    };
    println!("  dog.describe() = {} (方法被'继承'了)", dog.describe());
    println!("  dog.bark()     = {}", dog.bark());
    // 想在 Dog 上"覆盖" name，只能加一个同名固有方法; 但 Animal::describe 看不到它
    struct Puppy {
        animal: Animal,
    }
    impl Deref for Puppy {
        type Target = Animal;
        fn deref(&self) -> &Animal {
            &self.animal
        }
    }
    impl Puppy {
        fn name(&self) -> String {
            format!("little {}", self.animal.name)
        }
    }
    let p = Puppy {
        animal: Animal { name: "Max".into() },
    };
    println!("  p.name()       = {} (固有方法优先)", p.name());
    println!(
        "  p.describe()   = {} (describe 里调的仍是 Animal::name，没有覆盖)",
        p.describe()
    );
}

// ---------------------------------------------------------------------------
// 3. 陷阱 B: trait 约束不认 Deref
// ---------------------------------------------------------------------------

trait Named {
    fn name(&self) -> String;
}

impl Named for Animal {
    fn name(&self) -> String {
        self.name.clone()
    }
}

fn describe_via_generic<T: Named>(t: &T) -> String {
    format!("generic sees {}", t.name())
}

fn section_trap_b() {
    println!("\n== 3. 陷阱 B: 泛型约束 / trait 对象都不认 Deref ==");
    let dog = Dog {
        animal: Animal { name: "Rex".into() },
    };
    println!("  传 &Animal 可以: {}", describe_via_generic(&dog.animal));
    // println!("{}", describe_via_generic(&dog)); // E0277: Dog 没实现 Named
    // 解引用强制转换只发生在"目标类型已知"的位置 (如 `&Dog` -> `&Animal` 的函数参数)，
    // 泛型参数 T 要靠推断，编译器不会替你试 Deref。
    println!("  手动解引用 &*dog 可以: {}", describe_via_generic(&*dog));
}

// ---------------------------------------------------------------------------
// 4. 陷阱 C: DerefMut 破坏不变量
// ---------------------------------------------------------------------------

/// 不变量: 内部永远升序。
#[derive(Debug)]
struct Sorted(Vec<i32>);

impl Sorted {
    fn new(mut v: Vec<i32>) -> Self {
        v.sort_unstable();
        Sorted(v)
    }
    /// 安全的写操作: 保持有序。
    fn insert(&mut self, x: i32) {
        let pos = self.0.binary_search(&x).unwrap_or_else(|p| p);
        self.0.insert(pos, x);
    }
    fn is_sorted_invariant(&self) -> bool {
        self.0.is_sorted()
    }
}

// 只读 Deref 到切片: 合理 (标准库的 String -> str, Vec<T> -> [T] 就是这样)
impl Deref for Sorted {
    type Target = [i32];
    fn deref(&self) -> &[i32] {
        &self.0
    }
}

// 同时给 DerefMut: 坏主意! 切片上的 `swap`/`sort_by`/`reverse`/`fill`... 都能直接破坏不变量。
// (这里 DerefMut<Target=[i32]> 不能 push，但能 reverse/swap，足以破坏有序性。)
impl DerefMut for Sorted {
    fn deref_mut(&mut self) -> &mut [i32] {
        &mut self.0
    }
}

fn section_trap_c() {
    println!("\n== 4. 陷阱 C: DerefMut 把不变量交了出去 ==");
    let mut s = Sorted::new(vec![5, 1, 3]);
    println!("  创建 {s:?}, 有序={}", s.is_sorted_invariant());
    s.insert(4);
    println!("  insert(4) => {s:?}, 有序={}", s.is_sorted_invariant());
    println!(
        "  只读 API 白送: first={:?} len={} binary_search(3)={:?}",
        s.first(),
        s.len(),
        s.binary_search(&3)
    );
    s.reverse(); // 来自 [i32] 的 &mut 方法，通过 DerefMut
    println!(
        "  s.reverse() => {s:?}, 有序={} (被外部破坏了!)",
        s.is_sorted_invariant()
    );
    println!("  结论: 只实现只读 Deref (或 AsRef<[i32]>)，写操作自己提供方法。");
}

// ---------------------------------------------------------------------------
// 5. 正确的委托
// ---------------------------------------------------------------------------

/// 做法 1: 显式转发需要的方法，加上 AsRef 供只读访问。
struct Username(String);

impl Username {
    fn new(s: &str) -> Result<Self, &'static str> {
        if s.is_empty() || s.contains(char::is_whitespace) {
            Err("username must be non-empty without whitespace")
        } else {
            Ok(Username(s.to_lowercase()))
        }
    }
    // 只转发真正想暴露的
    fn len(&self) -> usize {
        self.0.len()
    }
    fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

impl AsRef<str> for Username {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Username {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

fn greet(name: impl AsRef<str>) -> String {
    format!("hello, {}", name.as_ref())
}

/// 做法 2: 组合 + 把"共同行为"提成 trait，然后为组合体实现这个 trait。
trait HasName {
    fn name(&self) -> String;
    fn describe(&self) -> String {
        format!("I am {}", self.name()) // 默认方法调用 trait 方法 => 这里才有多态
    }
}

struct Cat {
    animal: Animal,
}
struct Parrot {
    animal: Animal,
}

impl HasName for Cat {
    fn name(&self) -> String {
        self.animal.name()
    }
}
impl HasName for Parrot {
    fn name(&self) -> String {
        format!("{} (the parrot)", self.animal.name())
    }
    // describe 不用重写: 默认实现里的 self.name() 会走到这里的 name
}

fn section_good_delegation() {
    println!("\n== 5. 正确的委托 ==");
    let u = Username::new("Alice").unwrap();
    println!(
        "  Username: {u} len={} empty={} greet={}",
        u.len(),
        u.is_empty(),
        greet(&u)
    );
    println!("  非法: {:?}", Username::new("a b").err());
    let zoo: Vec<Box<dyn HasName>> = vec![
        Box::new(Cat {
            animal: Animal { name: "Tom".into() },
        }),
        Box::new(Parrot {
            animal: Animal {
                name: "Polly".into(),
            },
        }),
    ];
    for z in &zoo {
        println!("  {}", z.describe()); // 动态分发: 每个类型走自己的 name()
    }
    // 做法 3: 方法很多又懒得手写? 社区有 `delegate`、`ambassador`、`derive_more` 等 crate，见 x03-community-crates.md
}

fn main() {
    section_good();
    section_trap_a();
    section_trap_b();
    section_trap_c();
    section_good_delegation();
}
