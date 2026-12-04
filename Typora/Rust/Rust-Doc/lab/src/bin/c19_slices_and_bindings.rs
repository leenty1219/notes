//! # c19_slices_and_bindings：切片模式、`ref`/`ref mut`、默认绑定模式
//!
//! 运行：`cargo run -p lab --bin c19_slices_and_bindings`
//!
//! 观察：
//! - 切片模式：`[first, .., last]`、`[head, rest @ ..]`、`[a, b]`，以及用递归做求和。
//! - match ergonomics（默认绑定模式）：对 `&Option<String>` 写 `Some(s)`，`s` 自动变成 `&String`。
//! - 老式 `ref` / `ref mut`：什么时候还需要。
//! - 2024 edition 对"默认绑定模式下写 ref/&/mut"收紧了规则。
//!
//! 试着改改：
//! 1. 删掉 `[]` 分支：E0004（`&[]` 未覆盖）。
//! 2. 对 `&mut Option<String>` 里的值写 `Some(s)` 然后 `s.push('!')`：能行，s 是 `&mut String`。
//! 3. 在 2024 edition 的默认绑定模式下写 `Some(ref s)`（对 `&Option<_>`）：报错 "cannot explicitly borrow within an implicitly-borrowing pattern"（没有 E 码）。把它改回 `Some(s)`。
//! 4. 把 `if let [a, b] = v[..]` 的 `v` 改成 3 个元素，观察走 else。

fn sum(xs: &[i32]) -> i32 {
    match xs {
        [] => 0,
        [head, rest @ ..] => head + sum(rest),
    }
}

fn describe(xs: &[i32]) -> String {
    match xs {
        [] => "空".into(),
        [x] => format!("一个: {x}"),
        [first, last] => format!("两个: {first}, {last}"),
        [first, .., last] => format!("多个: 首 {first} 尾 {last}"),
    }
}

fn middle_sum(xs: &[i32]) -> Option<i32> {
    // [_, mid @ .., _]：中间部分绑定成子切片
    if let [_, mid @ .., _] = xs {
        Some(mid.iter().sum())
    } else {
        None
    }
}

fn main() {
    println!("== 1. 切片模式 ==");
    for v in [&[][..], &[1], &[1, 2], &[1, 2, 3, 4]] {
        println!("  {:?} -> {}", v, describe(v));
    }
    println!("  sum = {}", sum(&[1, 2, 3, 4]));
    println!(
        "  middle_sum([1,2,3,4]) = {:?}, middle_sum([1]) = {:?}",
        middle_sum(&[1, 2, 3, 4]),
        middle_sum(&[1])
    );

    // 数组上也可以固定长度解构，并绑定中间
    let arr = [1, 2, 3, 4, 5];
    let [a, b, rest @ ..] = arr;
    println!("  a={a} b={b} rest={rest:?} (rest 是 [i32;3] 数组)");

    // 字符串切片：不能直接对 str 做切片模式，但可以对 bytes / chars().collect 的 Vec
    let words = vec!["cmd", "arg1", "arg2"];
    match words.as_slice() {
        ["cmd", args @ ..] => println!("  命令，参数 {args:?}"),
        _ => println!("  未知"),
    }

    println!("== 2. 默认绑定模式 (match ergonomics) ==");
    let opt: Option<String> = Some("hello".into());
    // 对 &Option<String> 匹配：s 自动是 &String，不会移动
    if let Some(s) = &opt {
        println!("  借用: {s}（len {}）", s.len());
    }
    let mut opt2: Option<String> = Some("hey".into());
    if let Some(s) = &mut opt2 {
        s.push('!'); // s: &mut String
    }
    println!("  opt2 = {opt2:?}");

    println!("== 3. ref / ref mut（老写法，仍可用）==");
    let pair = (String::from("left"), String::from("right"));
    let (ref l, ref r) = pair; // 借用而不是移动
    println!("  l={l} r={r}, pair 仍可用: {}", pair.0);
    let mut t = (1, 2);
    let (ref mut m, _) = t;
    *m += 10;
    println!("  t = {t:?}");

    println!("== 4. 解构后部分移动 ==");
    let user = (String::from("alice"), 30);
    let (name, age) = user; // name 被移动出来；age 是 Copy
    println!("  {name} {age}");
    // println!("{}", user.0); // E0382：user.0 已被移动

    println!("== 5. 对切片的元素做 match ==");
    let v = [10, 20];
    if let [a, b] = v[..] {
        println!("  恰好两个: {a} {b}");
    } else {
        println!("  不是两个");
    }
}
