//! # c03_loops:loop、while、for、标签、break 带值
//!
//! 运行:`cargo run -p lab --bin c03_loops`
//!
//! 对应文档:docs/ch03-common-concepts.md(3.5 控制流 / 循环)
//!
//! ## 观察什么
//! - 三种循环:`loop`(无限)、`while`(条件)、`for`(遍历迭代器)。日常 90% 用 `for`。
//! - `loop` 可以 `break 值;`,让整个 loop 表达式有值(`while` / `for` 不行,因为它们可能一次都没执行)。
//! - 循环标签 `'outer:` 让内层 `break` / `continue` 能直达外层。
//! - `for i in 0..5` 是半开区间(不含 5),`0..=5` 才含 5。
//! - 遍历数组/Vec 用 `for x in &v` / `for x in v.iter()`,不用下标——更快(没有边界检查)也更安全。
//!
//! ## 试着改改
//! 1. 写 `let x = while true { break 5; };`。预期:`error[E0571]: `break` with value from a `while` loop`。
//! 2. 写 `for i in 0..5 { println!("{i}"); } println!("{i}");`。预期:`error[E0425]: cannot find value `i` in this scope`。
//! 3. 写 `'a: loop { break 'b; }`。预期:`error[E0426]: use of undeclared label `'b``。
//! 4. 写 `let a = [1, 2, 3]; for i in 0..=3 { println!("{}", a[i]); }`(后一版用变量做上界以逃过编译期检查),
//!    体会“用下标遍历”为什么容易越界 panic,而 `for x in a` 不会。
//! 5. 写 `for i in (0..10).step_by(0) {}`,运行。预期:panic `assertion failed: step != 0`。
//! 6. 写 `for i in 5..0 { }`,理解“空区间”不会报错也不会执行;要倒着数用 `(0..5).rev()`。

/// 带标签的块:在块里任何位置 `break '标签 值` 都能提前给出整个块的值。
/// 单独放进函数,是为了让参数对编译器“不是常量”(否则 clippy 会说某个分支永远不会发生)。
fn classify(grid: &[[i32; 3]]) -> &'static str {
    'check: {
        if grid.is_empty() {
            break 'check "空";
        }
        if grid.len() == 1 {
            break 'check "单行";
        }
        "多行" // 块的最后一个表达式是默认值
    }
}

fn main() {
    println!("[步骤1] loop + break 带值");
    let mut counter = 0;
    let result = loop {
        counter += 1;
        if counter == 10 {
            break counter * 2; // 跳出并把值交给 result
        }
    };
    println!("  result = {result}");

    println!("[步骤2] continue:跳过本轮剩余部分");
    let mut n = 0;
    let mut odd_sum = 0;
    loop {
        n += 1;
        if n > 10 {
            break;
        }
        if n % 2 == 0 {
            continue;
        }
        odd_sum += n;
    }
    println!("  1..=10 里奇数之和 = {odd_sum}");

    println!("[步骤3] 循环标签:break / continue 跳到指定外层");
    let mut count = 0;
    'counting_up: loop {
        println!("  count = {count}");
        let mut remaining = 10;
        loop {
            println!("    remaining = {remaining}");
            if remaining == 9 {
                break; // 只退出内层
            }
            if count == 2 {
                break 'counting_up; // 直接退出外层
            }
            remaining -= 1;
        }
        count += 1;
    }
    println!("  结束时 count = {count}");

    println!("[步骤4] 用标签在二维数组里找第一个目标");
    let grid = [[1, 2, 3], [4, 5, 6], [7, 8, 9]];
    let mut found = None;
    'rows: for (r, row) in grid.iter().enumerate() {
        for (c, &v) in row.iter().enumerate() {
            if v == 6 {
                found = Some((r, c));
                break 'rows;
            }
        }
    }
    println!("  6 在 {found:?}");

    println!("[步骤5] 带标签的块:在块里提前 break 并给出值(Rust 1.65+)");
    let kind = classify(&grid);
    println!("  grid 是 {kind}");

    println!("[步骤6] while:条件循环");
    let mut number = 3;
    while number != 0 {
        println!("  {number}!");
        number -= 1;
    }
    println!("  发射!");

    println!("[步骤7] while let:模式不匹配时结束(常用于栈/队列/迭代器)");
    let mut stack = vec![1, 2, 3];
    while let Some(top) = stack.pop() {
        println!("  弹出 {top}");
    }
    println!("  栈已空:{stack:?}");

    println!("[步骤8] for 遍历集合(推荐)");
    let a = [10, 20, 30, 40, 50];
    for element in a {
        print!("  {element}");
    }
    println!("  <- 按值遍历数组");
    for element in &a {
        print!("  {element}");
    }
    println!("  <- 按引用遍历(元素类型是 &i32)");
    for (index, value) in a.iter().enumerate() {
        print!("  [{index}]={value}");
    }
    println!("  <- enumerate 同时拿下标与值");

    println!("[步骤9] 区间:半开 .. 与闭合 ..=,以及 rev / step_by");
    print!("  (1..4)       :");
    for n in 1..4 {
        print!(" {n}");
    }
    println!();
    print!("  (1..=4)      :");
    for n in 1..=4 {
        print!(" {n}");
    }
    println!();
    print!("  (1..4).rev() :");
    for n in (1..4).rev() {
        print!(" {n}");
    }
    println!();
    print!("  (0..10).step_by(3):");
    for n in (0..10).step_by(3) {
        print!(" {n}");
    }
    println!();
    print!("  (0..=10).rev().step_by(5):");
    for n in (0..=10).rev().step_by(5) {
        print!(" {n}");
    }
    println!();
    #[allow(clippy::reversed_empty_ranges)] // 故意写倒序区间,演示它是空的
    let empty_count = (5..0).count();
    println!("  (5..0) 是空区间:{empty_count} 次迭代");
    println!(
        "  区间也是值:(1..4).len() = {}, (1..=4).contains(&4) = {}",
        (1..4).len(),
        (1..=4).contains(&4)
    );

    println!("[步骤10] 同时遍历多个:zip / chain / windows / chunks");
    let names = ["a", "b", "c"];
    let nums = [1, 2, 3];
    for (n, x) in names.iter().zip(nums.iter()) {
        print!("  {n}{x}");
    }
    println!("  <- zip");
    for w in nums.windows(2) {
        print!("  {w:?}");
    }
    println!("  <- windows(2) 滑动窗口");
    for c in [1, 2, 3, 4, 5].chunks(2) {
        print!("  {c:?}");
    }
    println!("  <- chunks(2) 分块");
    let s: Vec<i32> = (1..3).chain(7..9).collect();
    println!("  (1..3).chain(7..9) = {s:?}");

    println!("[步骤11] 遍历字符串:chars / bytes / char_indices / lines / split");
    for (i, ch) in "a你b".char_indices() {
        print!("  [{i}]{ch}");
    }
    println!("  <- char_indices:下标是字节偏移,中文占 3 字节");
    for line in "第一行\n第二行\r\n第三行".lines() {
        print!("  {line}");
    }
    println!("  <- lines");

    println!("[步骤12] 修改被遍历的元素:iter_mut");
    let mut v = vec![1, 2, 3];
    for x in v.iter_mut() {
        *x *= 10; // 解引用后修改
    }
    println!("  v = {v:?}");

    println!("[步骤13] 倒计时的 Rust 写法(书里的例子)");
    for number in (1..4).rev() {
        print!("{number}! ");
    }
    println!("发射!");

    println!("[步骤14] 忽略循环变量:用 _");
    let mut sum = 0;
    for _ in 0..3 {
        sum += 5;
    }
    println!("  sum = {sum}");

    println!("[步骤15] 用迭代器代替“循环 + 累加”");
    let total: i32 = (1..=100).sum();
    let evens: Vec<i32> = (1..=10).filter(|n| n % 2 == 0).collect();
    println!("  1..=100 之和 = {total},偶数 = {evens:?}");
}
