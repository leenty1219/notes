//! # c13_iterator_basics：Iterator trait、next、for 循环脱糖、iter / iter_mut / into_iter
//!
//! 运行：`cargo run -p lab --bin c13_iterator_basics`
//!
//! 观察：
//! - 步骤 1：手动调用 `next()`，看到 `Some(&1)`、`Some(&2)`、…、`None`；迭代器用完后继续调用仍返回 `None`（通常如此）。
//! - 步骤 2：`for` 循环脱糖：编译器把 `for x in v` 展开成 `loop { match iter.next() {..} }`。
//! - 步骤 3：`iter()` / `iter_mut()` / `into_iter()` 三种迭代器分别产出 `&T` / `&mut T` / `T`。
//! - 步骤 4：`for x in &v` / `&mut v` / `v` 分别等价于上面哪一种。
//! - 步骤 5：消费者（`sum`）拿走迭代器所有权；适配器（`map`）产出新迭代器且是惰性的。
//! - 步骤 6：为什么迭代时不能修改集合（借用检查器取代了 C++/Java 的“迭代器失效”运行时错误）。
//! - 步骤 7：`Item` 关联类型长什么样：用 `std::any::type_name` 打印真实类型。
//!
//! ## 试着改改
//! 1. 步骤 1：把 `let mut it = v.iter();` 的 `mut` 删掉：E0596（`next` 需要 `&mut self`）。
//! 2. 步骤 5：在 `sum()` 之后再使用迭代器变量：E0382（`sum` 拿走了所有权）。
//! 3. 步骤 6：取消 `v.push(4)` 那行注释：E0502（迭代器还借着 `v`，不能同时可变借用）。
//! 4. 步骤 3：对 `iter()` 产出的元素尝试 `*x += 1`：E0594（`&i32` 是只读引用）。
//! 5. 步骤 4：`for x in v` 之后再用 `v`：E0382（`v` 被 `into_iter` 移走）。

fn type_of<T>(_: &T) -> &'static str {
    std::any::type_name::<T>()
}

fn step1_next_by_hand() {
    println!("== 步骤 1: 手动调用 next ==");
    let v = [1, 2, 3];
    let mut it = v.iter(); // 需要 mut：next() 会修改迭代器内部的“游标”
    println!("  next -> {:?}", it.next());
    println!("  next -> {:?}", it.next());
    println!("  next -> {:?}", it.next());
    println!("  next -> {:?}（耗尽）", it.next());
    println!(
        "  next -> {:?}（再调用仍是 None，但标准只保证到第一个 None，之后行为靠 fuse() 保证）",
        it.next()
    );
}

// 故意手写 loop/while let 来展示 for 的脱糖；clippy 会建议改回 for，这里正是要演示它的反面。
#[allow(clippy::while_let_loop, clippy::while_let_on_iterator)]
fn step2_for_desugar() {
    println!("\n== 步骤 2: for 循环的脱糖 ==");
    let v = vec!["a", "b", "c"];

    // 你写的：
    for s in &v {
        print!("  for 版: {s}");
    }
    println!();

    // 编译器大致展开成的样子（用 IntoIterator::into_iter + loop + match）：
    let mut iter = IntoIterator::into_iter(&v);
    loop {
        match iter.next() {
            Some(s) => print!("  脱糖版: {s}"),
            None => break,
        }
    }
    println!();

    // while let 版（同样的东西）
    let mut iter = v.iter();
    while let Some(s) = iter.next() {
        print!("  while let 版: {s}");
    }
    println!();
}

fn step3_three_iterators() {
    println!("\n== 步骤 3: iter / iter_mut / into_iter ==");
    let mut v = vec![10, 20, 30];

    // iter(): 产出 &T，只读
    let borrowed: Vec<&i32> = v.iter().collect();
    println!(
        "  iter()      产出 &i32: {borrowed:?}   类型 {}",
        type_of(&borrowed[0])
    );

    // iter_mut(): 产出 &mut T，可就地修改
    for x in v.iter_mut() {
        *x += 1; // 解引用后赋值
    }
    println!("  iter_mut()  产出 &mut i32，改完: {v:?}");

    // into_iter(): 产出 T，v 被消耗
    let owned: Vec<i32> = v.into_iter().map(|x| x * 2).collect();
    println!("  into_iter() 产出 i32，消耗 v: {owned:?}");
    // println!("{v:?}"); // 取消注释 => E0382: borrow of moved value: `v`

    // 对 String 这类非 Copy 元素，区别更明显：into_iter 把每个 String 的所有权交给你。
    let names = vec![String::from("x"), String::from("y")];
    let upper: Vec<String> = names.into_iter().map(|s| s.to_uppercase()).collect();
    println!("  String 的 into_iter: {upper:?}");
}

fn step4_for_forms() {
    println!("\n== 步骤 4: for x in v / &v / &mut v ==");
    let mut v = vec![1, 2, 3];

    for x in &v {
        // 等价 v.iter()；x: &i32
        print!("  &v => {x}");
    }
    println!();

    for x in &mut v {
        // 等价 v.iter_mut()；x: &mut i32
        *x *= 10;
    }
    println!("  &mut v 改完: {v:?}");

    for x in v {
        // 等价 v.into_iter()；x: i32；v 被消耗
        print!("  v => {x}");
    }
    println!("（此后 v 不能再用）");
}

fn step5_consumers_and_adapters() {
    println!("\n== 步骤 5: 消费者 vs 适配器 ==");
    let v = [1, 2, 3];

    // 适配器：返回新迭代器，不执行任何东西
    let adapted = v.iter().map(|x| x + 1);
    println!("  adapted 的类型: {}", type_of(&adapted));
    // 消费者：驱动迭代并产出最终结果
    let total: i32 = adapted.sum();
    println!("  sum 之后 total = {total}（adapted 已被 sum 拿走）");
    // println!("{}", adapted.count()); // 取消注释 => E0382: use of moved value: `adapted`

    let doubled: Vec<i32> = v.iter().map(|x| x * 2).collect();
    println!("  collect: {doubled:?}");
}

fn step6_no_iterator_invalidation() {
    println!("\n== 步骤 6: 迭代时修改集合：编译期就被拒绝 ==");
    let mut v = vec![1, 2, 3];
    for x in &v {
        println!("  看到 {x}");
        // v.push(4); // 取消注释 => E0502: cannot borrow `v` as mutable because it is also borrowed as immutable
    }
    // C++: 在 range-for 里 push_back 可能让迭代器失效 => 未定义行为
    // Java: 在 for-each 里 list.add => 运行时抛 ConcurrentModificationException
    // Rust: `for x in &v` 持有对 v 的不可变借用，整个循环期间不能可变借用 v，直接编译不过。
    v.push(4);
    println!("  循环结束后借用已释放，可以 push 了: {v:?}");

    // 想一边遍历一边删除元素？用 retain / drain / 收集到新 Vec，而不是手写下标。
    v.retain(|x| x % 2 == 0);
    println!("  retain 保留偶数: {v:?}");
}

fn step7_item_types() {
    println!("\n== 步骤 7: Item 关联类型的真身 ==");
    let v = [1, 2, 3];
    println!("  v.iter()       的类型: {}", type_of(&v.iter()));
    let mut it = v.iter();
    let first = it.next();
    println!("  it.next()      的类型: {}", type_of(&first));
    println!("  (0..3)         的类型: {}", type_of(&(0..3)));
    println!("  \"ab\".chars()   的类型: {}", type_of(&"ab".chars()));
    println!(
        "  .map(..)       的类型: {}",
        type_of(&v.iter().map(|x| x + 1))
    );
}

fn main() {
    step1_next_by_hand();
    step2_for_desugar();
    step3_three_iterators();
    step4_for_forms();
    step5_consumers_and_adapters();
    step6_no_iterator_invalidation();
    step7_item_types();
}
