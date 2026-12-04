//! # c04_ownership_move：所有权三规则、移动（move）、克隆（clone）、函数与所有权
//!
//! 运行：`cargo run -p lab --bin c04_ownership_move`
//!
//! ## 观察什么
//! - 步骤 2：`let s2 = s1;` 之后 s1 就不能用了——但编译器是在「编译期」拦住的，运行时没有任何开销。
//! - 步骤 3：`clone()` 真的复制了堆内存：看两个 String 的堆指针不同。
//! - 步骤 2 里打印的 `as_ptr()`：移动前后「堆数据」的地址不变，变的只是「谁拥有它」。
//! - 步骤 5：把所有权传给函数后，调用方就再也拿不回来了（除非函数还给你）。
//!
//! ## 试着改改
//! 1. 把步骤 2 里注释掉的 `println!("{s1}")` 取消注释 → 编译错误 E0382（borrow of moved value）。
//! 2. 在步骤 5 里，`takes_ownership(greeting)` 之后再用 `greeting` → E0382。
//! 3. 把步骤 4 的 `let b = a;`（i32）改成 `String`：先 `let a = String::from("x");`，
//!    之后继续用 a → E0382。体会 Copy 与 move 的差别。
//! 4. 给步骤 3 的 `s3.clone()` 去掉 `.clone()`，再用 s3 → E0382。

fn step(n: u32, title: &str) {
    println!("\n── 步骤 {n}：{title} ──");
}

/// 参数是 String（按值）：调用时所有权「搬进」函数；函数结束时 s 被 drop，堆内存释放。
fn takes_ownership(s: String) {
    println!("  [takes_ownership] 我现在拥有 {s:?}，函数结束时它会被释放");
}

/// 参数是 i32（Copy）：传进去的是一份拷贝，原变量依然可用。
fn makes_copy(n: i32) {
    println!("  [makes_copy] 收到拷贝 {n}");
}

/// 把所有权「借道」还回去：返回值也可以转移所有权。
fn gives_ownership() -> String {
    let s = String::from("来自 gives_ownership");
    println!("  [gives_ownership] 创建了 {s:?}，马上把所有权交出去");
    s // 不写 return，最后一个表达式就是返回值；所有权移出函数
}

/// 拿进来再原样还回去：这就是书里说的「啰嗦」写法，后面用引用来解决。
fn takes_and_gives_back(s: String) -> String {
    s
}

/// 反模式：为了拿回 String 又要同时返回长度，只能返回元组。
fn calculate_length_ugly(s: String) -> (String, usize) {
    let len = s.len();
    (s, len)
}

/// 正解：借用（&String / 更好是 &str）。详见 c04_borrowing。
fn calculate_length(s: &str) -> usize {
    s.len()
}

fn main() {
    println!("=== 所有权演示 ===");
    println!(
        "三条规则：1) 每个值有且只有一个所有者；2) 同一时刻只有一个所有者；3) 所有者离开作用域，值被 drop。"
    );

    // ───────────────────────────────────────────────
    step(1, "作用域与 Drop：值在所有者离开作用域时释放");
    {
        let inner = String::from("我只活在这个花括号里");
        println!("  inner = {inner}");
    } // ← 这里 inner 被 drop（编译器自动插入释放代码，类似 C++ 的 RAII 析构）
    println!("  花括号结束了，inner 已被释放（再用它是编译错误 E0425）");

    // ───────────────────────────────────────────────
    step(2, "移动（move）：浅拷贝 + 让旧变量失效");
    let s1 = String::from("hello");
    // String 在栈上是三个字：指针 / 长度 / 容量；堆上才是真正的 "hello"。
    println!(
        "  s1 的堆地址 = {:p}，len = {}，capacity = {}",
        s1.as_ptr(),
        s1.len(),
        s1.capacity()
    );
    let s2 = s1; // 只复制那三个字（memcpy），然后把 s1 标记为「已移走」
    println!(
        "  s2 的堆地址 = {:p}  ← 和上面一样！堆里的数据没动，只是换了主人",
        s2.as_ptr()
    );
    // println!("{s1}"); // ← 取消注释：error[E0382]: borrow of moved value: `s1`
    println!("  s2 = {s2}（s1 已失效，所以不会发生 double free）");

    // ───────────────────────────────────────────────
    step(3, "克隆（clone）：显式的深拷贝");
    let s3 = String::from("world");
    let s4 = s3.clone(); // 堆内存也复制一份：有开销，所以必须显式写出来
    println!("  s3 = {s3} @ {:p}", s3.as_ptr());
    println!(
        "  s4 = {s4} @ {:p}  ← 地址不同，是两块独立的堆内存",
        s4.as_ptr()
    );

    // ───────────────────────────────────────────────
    step(4, "Copy：栈上小数据，赋值就是拷贝，旧变量继续可用");
    let a = 5;
    let b = a;
    println!("  a = {a}, b = {b}（i32 实现了 Copy，所以 a 没失效）");
    let t1 = (1, 2.5, 'x'); // 全部成员都是 Copy → 元组也是 Copy
    let t2 = t1;
    println!("  t1 = {t1:?}, t2 = {t2:?}");
    let arr = [1, 2, 3];
    let arr2 = arr; // [i32; 3] 也是 Copy
    println!("  arr = {arr:?}, arr2 = {arr2:?}");

    // ───────────────────────────────────────────────
    step(5, "函数与所有权：传参 = 赋值（move 或 copy）");
    let greeting = String::from("你好");
    takes_ownership(greeting); // greeting 的所有权搬进函数
    // println!("{greeting}"); // ← E0382
    let n = 42;
    makes_copy(n);
    println!("  n 仍然可用：{n}");

    // ───────────────────────────────────────────────
    step(6, "返回值也能转移所有权");
    let got = gives_ownership();
    println!("  收到：{got}");
    let got = takes_and_gives_back(got); // 同名遮蔽（shadowing）：新的 got 接住还回来的值
    println!("  还回来了：{got}");

    // ───────────────────────────────────────────────
    step(7, "反模式：用返回元组来「还」所有权");
    let text = String::from("hello world");
    let (text, len) = calculate_length_ugly(text); // 又要还又要算，很笨重
    println!("  元组返回法：{text:?} 长度 {len}");
    let len2 = calculate_length(&text); // 借用：不转移所有权，text 原地可用
    println!("  借用法：{text:?} 长度 {len2}  ← 这才是正解，见 c04_borrowing");

    // ───────────────────────────────────────────────
    step(8, "重新赋值会立刻 drop 旧值");
    let mut s = String::from("旧值");
    println!("  s = {s}");
    s = String::from("新值"); // 「旧值」的堆内存在这一行被释放
    println!("  s = {s}（旧值已被释放，没有泄漏、没有 GC）");

    println!("\n=== 结束：main 返回时，剩下的变量按声明的逆序被 drop ===");
}
