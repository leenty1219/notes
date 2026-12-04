//! # c04_borrowing：引用与借用、可变引用的独占性、NLL、两阶段借用、重借用
//!
//! 运行：`cargo run -p lab --bin c04_borrowing`
//!
//! ## 观察什么
//! - `&T` 可以同时有很多个；`&mut T` 同一时刻只能有一个，且此时不能有任何 `&T`。
//! - 「读者共享 XOR 写者独占」：这条规则在编译期消灭了数据竞争和迭代器失效。
//! - NLL（Non-Lexical Lifetimes，非词法生命周期）：借用在「最后一次使用」处就结束，不是等到花括号结束。
//! - 两阶段借用：`v.push(v.len())` 能编译，是因为 push 的 `&mut v` 先「预约」、参数算完才真正生效。
//! - 重借用（reborrow）：把 `&mut T` 传给函数两次，是因为编译器自动写成了 `&mut *r`。
//! - `split_at_mut`：同一个切片拆成两个互不重叠的 `&mut`。
//!
//! ## 试着改改
//! 1. 步骤 3：在 `m` 还在使用时再写一个 `let m2 = &mut text;` 并同时使用两者 → E0499。
//! 2. 步骤 2：持有 `r1`（`&s`）的同时调用 `s.push_str("x")`，之后继续用 `r1` → E0502。
//! 3. 步骤 5：把 `println!("{first}")` 挪到 `v.push(4)` 之后 → E0502（NLL 也救不了了）。
//! 4. 取消注释 `dangle()` 函数 → E0106（缺少生命周期说明符）；改成在函数里 `return &local` → E0515。
//! 5. 步骤 9：写 `let a = &mut arr[0]; let b = &mut arr[5];` 并同时使用 → E0499。

fn step(n: u32, title: &str) {
    println!("\n── 步骤 {n}：{title} ──");
}

/// 只读借用：参数是 &String，函数结束只是「借用结束」，不会 drop。
/// （实战里更推荐 &str，clippy 的 ptr_arg 会提醒；这里故意用 &String 对照书里的写法。）
#[allow(clippy::ptr_arg)]
fn len_of(s: &String) -> usize {
    s.len()
}

/// 更通用的写法：接收 &str，调用方可以传 &String（自动解引用转换）也可以传字面量。
fn len_of_str(s: &str) -> usize {
    s.len()
}

/// 可变借用：通过 &mut 修改调用方的数据。
fn append_world(s: &mut String) {
    s.push_str("，世界");
}

fn bump(n: &mut i32) {
    *n += 1;
}

// ❌ 悬垂引用：取消注释会得到 E0106（需要生命周期说明符）：
// fn dangle() -> &String {
//     let s = String::from("hi");
//     &s
// }
//
// ✅ 解决：直接把所有权返回
fn no_dangle() -> String {
    String::from("hi")
}

fn main() {
    println!("=== 引用与借用 ===");

    step(1, "共享引用 &T：只借不拿，调用后原变量依然可用");
    let s = String::from("hello");
    let n = len_of(&s);
    println!("  '{s}' 的长度是 {n}（s 没被移走）");
    println!(
        "  &String 传给 &str 参数（deref coercion）：{}，字面量也行：{}",
        len_of_str(&s),
        len_of_str("字面量")
    );
    let r = &s;
    println!(
        "  引用本身只是个指针：r 指向 {:p}，s 的堆数据在 {:p}（r 是栈上的 8 字节指针）",
        r,
        s.as_ptr()
    );
    println!(
        "  size_of::<&String>() = {} 字节",
        std::mem::size_of::<&String>()
    );

    step(2, "同时存在多个共享引用没问题");
    let r1 = &s;
    let r2 = &s;
    let r3 = &s;
    println!("  {r1} {r2} {r3}（只读是线程安全的、不会互相打架）");

    step(3, "可变引用 &mut T：需要 let mut，且同一时刻只能有一个");
    let mut text = String::from("你好");
    append_world(&mut text);
    println!("  修改后：{text}");
    {
        let m = &mut text;
        m.push('!');
        // let m2 = &mut text; m.push('?');   // ← E0499: cannot borrow `text` as mutable more than once
        println!("  通过 m 修改：{m}");
    } // m 的作用域在此结束，之后可以再借
    let m2 = &mut text;
    m2.push('?');
    println!("  新的可变引用：{m2}");

    step(4, "NLL：借用在「最后一次使用」处结束，不是花括号处");
    let mut data = String::from("data");
    let shared = &data;
    println!("  先读：{shared}"); // shared 最后一次使用
    let exclusive = &mut data; // OK：shared 已经「死了」
    exclusive.push_str("++");
    println!("  再写：{exclusive}");
    // 在旧版 Rust（2018 之前）这里会报错，因为 shared 的词法作用域还没结束。

    step(5, "NLL 无法救的情形：借用之后还要用");
    let mut v = vec![1, 2, 3];
    let first = &v[0];
    println!("  first = {first}（此后不再使用 first，所以下面 push 是合法的）");
    v.push(4); // 如果在这行之后还使用 first → E0502（push 可能重新分配内存，first 会悬垂）
    println!("  v = {v:?}");

    step(6, "为什么要有这条规则？—— 迭代器失效 / 悬垂指针");
    println!("  C++ 里：for (auto& x : v) v.push_back(x); 是未定义行为。");
    println!(
        "  Rust 里：for x in &v {{ v.push(*x); }} → 编译错误 E0502（遍历借用着 v，push 要独占 v）。"
    );
    let mut nums = vec![1, 2, 3];
    // 正确做法一：先收集再修改
    let doubled: Vec<i32> = nums.iter().map(|x| x * 2).collect();
    nums.extend(doubled);
    println!("  收集后再 extend：{nums:?}");
    // 正确做法二：用下标（每次只短暂借用）
    for i in 0..3 {
        let x = nums[i];
        nums.push(x + 100);
    }
    println!("  下标循环：{nums:?}");

    step(7, "两阶段借用（two-phase borrow）：v.push(v.len()) 能编译");
    let mut w = vec![10, 20];
    // 朴素理解：push 拿了 &mut w，参数里又读 w.len() → 冲突？
    // 实际：&mut w 先进入「预约」状态，参数求值完才「激活」。
    w.push(w.len());
    println!("  w = {w:?}");
    // 但是：let r = &mut w; r.push(w.len()); 就不行，因为 r 已经是激活的独占借用。

    step(8, "重借用（reborrow）：&mut 不是 Copy，却能连续传给函数");
    let mut counter = 0;
    let rc = &mut counter;
    bump(rc); // 实际上是 bump(&mut *rc)：临时重借用，用完归还
    bump(rc); // 所以 rc 这里依然可用
    bump(&mut *rc); // 显式写出来是一样的
    *rc += 10;
    println!("  counter = {counter}（rc 在上一行是最后一次使用）");
    // 显式重借用生成一个更短命的子借用：期间父引用 rc 被冻结
    let mut x = 1;
    let parent = &mut x;
    {
        let child = &mut *parent;
        *child += 1;
        // *parent += 100; // ← E0499：child 还活着时父引用不能用
        println!("  child 修改后 = {child}");
    }
    *parent += 100; // child 结束了，父引用恢复
    println!("  parent 恢复后 x = {x}");

    step(
        9,
        "&mut 是独占的：split_at_mut 把一个切片拆成两个不重叠的 &mut",
    );
    let mut arr = [1, 2, 3, 4, 5, 6];
    // let a = &mut arr[0]; let b = &mut arr[5];   // ← E0499：编译器无法证明下标不重叠
    let (left, right) = arr.split_at_mut(3);
    left[0] = 100;
    right[0] = 400;
    std::mem::swap(&mut left[1], &mut right[1]); // 跨两半交换：两个 &mut 指向不同内存
    println!("  arr = {arr:?}");
    // 同类 API：chunks_mut / iter_mut / split_first_mut / swap(i, j) / get_disjoint_mut

    step(10, "结构体的不同字段可以同时可变借用（编译器看得见字段）");
    struct Pair {
        a: String,
        b: String,
    }
    let mut pair = Pair {
        a: "A".into(),
        b: "B".into(),
    };
    let ra = &mut pair.a;
    let rb = &mut pair.b; // 不同字段，OK
    ra.push('1');
    rb.push('2');
    println!("  a = {}, b = {}", pair.a, pair.b);
    println!("  但如果通过方法 pair.get_a_mut() 借出，编译器只看签名，会认为整个 pair 被借走了");

    step(11, "悬垂引用：编译期就被拦住");
    let ok = no_dangle();
    println!("  返回所有权而不是引用：{ok}");

    step(12, "引用的引用与自动解引用");
    let inner = String::from("auto-deref");
    let r = &inner;
    let rr = &r;
    let rrr = &rr;
    println!(
        "  三层引用调用方法照样能用：len = {}（方法调用会自动解引用）",
        rrr.len()
    );
    println!("  但比较/运算有时要手动 *：{}", ***rrr == "auto-deref");

    println!("\n=== 结束 ===");
}
