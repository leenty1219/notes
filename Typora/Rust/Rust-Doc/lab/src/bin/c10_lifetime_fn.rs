//! # c10_lifetime_fn：函数签名里的生命周期标注（longest、多个生命周期、NLL、重借用）
//!
//! 运行：`cargo run -p lab --bin c10_lifetime_fn`
//!
//! 观察：`'a` 只是“关系声明”，不会延长任何值的寿命；返回引用的有效期 = 所有相关输入里最短的那个。
//!
//! ## 试着改改
//! 1. 在 `[步骤2]` 里把 `result` 的使用挪到内层 `{}` 之外：E0597（`string2` does not live long enough）。
//! 2. 把 `longest` 的签名改成 `fn longest(x: &str, y: &str) -> &str`：E0106（缺少生命周期说明符）。
//! 3. 把 `first_word_of_first` 的返回类型改成 `&'b str`：`lifetime may not live long enough`（返回的是 x 的内容，生命周期是 `'a`）。
//! 4. 在 `[步骤4]` 里，在 `let r = &mut v;` 之后、`r` 最后一次使用**之前**调用 `v.len()`：E0502。

/// 经典：返回值既可能来自 x 也可能来自 y，所以要求二者“至少活得一样久”：
/// 返回值有效期 = min(x 的有效期, y 的有效期)。
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}

/// 返回值只可能来自 x：y 不需要和返回值扯上关系，用不同的生命周期（甚至可以省略）。
fn first_of<'a>(x: &'a str, _y: &str) -> &'a str {
    x
}

/// 两个独立生命周期：返回值只借自 x。`'b` 没有必要起名，写成 `&str` 就行；这里为演示故意写出来。
#[allow(clippy::needless_lifetimes)] // 演示：显式写出两个生命周期
fn first_word_of_first<'a, 'b>(x: &'a str, _y: &'b str) -> &'a str {
    x.split_whitespace().next().unwrap_or("")
}

/// 从函数返回引用，必须来自参数；不能返回局部变量的引用。
/// 下面这个写不出来（注释打开 => E0515 / E0106）：
///
/// ```text
/// fn dangle() -> &String { let s = String::new(); &s }
/// ```
fn owned_instead() -> String {
    String::from("改成返回所有权")
}

/// 返回切片中最大值的引用：生命周期来自切片（唯一的引用参数 -> 省略规则 2）。
fn max_ref(v: &[i32]) -> Option<&i32> {
    v.iter().max()
}

/// 可变引用也有生命周期：重借用 reborrow。
fn push_twice(v: &mut Vec<i32>, x: i32) {
    v.push(x); // 这里 v 被“隐式重借用”：&mut *v，用完就还
    v.push(x);
}

fn main() {
    println!("[步骤1] longest：两个参数同寿");
    let string1 = String::from("long string is long");
    let string2 = String::from("xyz");
    println!(
        "  longest = {}",
        longest(string1.as_str(), string2.as_str())
    );

    println!("[步骤2] 不同作用域：返回值要在“较短的那个”存活期内使用");
    let string1 = String::from("long string is long");
    {
        let string2 = String::from("xyz");
        let result = longest(string1.as_str(), string2.as_str());
        println!("  内层作用域里使用 result = {result}"); // OK
    } // string2 在此被释放；result 若在这里之后使用就是 E0597

    println!("[步骤3] 返回值只依赖 x 时，y 可以是更短命的");
    let outer = String::from("hello world");
    let w;
    {
        let short_lived = String::from("tmp");
        w = first_of(&outer, &short_lived); // 返回值只借自 outer
        println!("  内部 first_of = {w}");
    }
    println!("  外部仍可用 w = {w}（因为不依赖 short_lived）");
    println!(
        "  first_word_of_first = {}",
        first_word_of_first(&outer, "ignored")
    );

    println!("[步骤4] NLL：借用在“最后一次使用”之后就结束，而不是作用域结束");
    let mut v = vec![1, 2, 3];
    let r = &mut v;
    push_twice(r, 9);
    println!("  r 最后一次使用 -> {r:?}");
    println!("  之后可以直接用 v：len = {}", v.len()); // r 已死，所以 OK
    let m = max_ref(&v);
    println!("  max_ref = {m:?}");
    // v.push(0); // 取消注释：m 在下一行还要用 => E0502
    println!("  m 又被用了一次 = {m:?}");

    println!("[步骤5] 想返回新数据就返回所有权：{}", owned_instead());
}
