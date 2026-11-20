//! # c03_compound:复合类型——元组、单元类型、数组、切片入门
//!
//! 运行:
//! - `cargo run -p lab --bin c03_compound`
//! - `cargo run -p lab --bin c03_compound -- --panic`  (故意越界,看 panic 信息;退出码 101)
//!
//! 对应文档:docs/ch03-common-concepts.md(复合类型)
//!
//! ## 观察什么
//! - 元组:长度固定、类型可以不同,用 `.0` `.1` 访问,或解构。
//! - 单元类型 `()`:零大小,是“没有返回值”的返回值。
//! - 数组 `[T; N]`:长度是**类型的一部分**,放在栈上;`[3; 5]` 是 5 个 3。
//! - 越界访问:**运行期** panic(不是未定义行为,和 C 不同);用 `get(i)` 得到 `Option` 就不会崩。
//! - 切片 `&[T]`:数组/向量的一段“视图”,不拥有数据(第 4 章细讲)。
//!
//! ## 试着改改
//! 1. 写 `let a = [1, 2, 3]; let b: [i32; 4] = a;`。预期:`error[E0308]: mismatched types`
//!    (expected an array with a size of 4, found one with a size of 3)。
//! 2. 写 `let a = [1, 2, 3]; a[10];`(字面量下标)。预期:**编译期**错误 `error: this operation will panic at runtime`
//!    (`unconditional_panic` lint)。想要运行期 panic 必须让下标是运行期才知道的值。
//! 3. 写 `let t = (1, 2); t.2;`。预期:`error[E0609]: no field `2` on type `({integer}, {integer})``。
//! 4. 写 `let a = [1, "x"];`。预期:`error[E0308]: mismatched types`(数组里元素类型必须一致)。
//! 5. 写 `let i: i32 = 1; let a = [1, 2, 3]; a[i];`。预期:`error[E0277]: the type `[{integer}]` cannot be indexed by `i32``。
//!    下标必须是 `usize`。

fn min_max(xs: &[i32]) -> (i32, i32) {
    // 返回元组,是 Rust 里“返回多个值”的标准写法
    let mut min = xs[0];
    let mut max = xs[0];
    for &x in xs {
        if x < min {
            min = x;
        }
        if x > max {
            max = x;
        }
    }
    (min, max)
}

fn do_nothing() {} // 没有写返回类型,实际返回 ()

fn main() {
    let want_panic = std::env::args().any(|a| a == "--panic");

    println!("[步骤1] 元组:类型可以不同");
    let tup: (i32, f64, u8) = (500, 6.4, 1);
    println!("  tup = {tup:?}");
    let (x, y, z) = tup; // 解构(destructuring)
    println!("  解构:x={x}, y={y}, z={z}");
    println!("  索引:tup.0={}, tup.1={}, tup.2={}", tup.0, tup.1, tup.2);
    let nested = ((1, 2), (3, 4));
    println!("  嵌套:nested.1.0 = {}", nested.1.0);
    let (_, second, _) = tup; // 用 _ 忽略不关心的
    println!("  只取第二个:{second}");
    let (min, max) = min_max(&[3, -1, 9, 4]);
    println!("  函数返回元组:min={min}, max={max}");

    println!("[步骤2] 元组的可变性与比较");
    let mut pair = (1, "one");
    pair.0 = 2; // 整个元组是 mut 才能改字段
    println!("  pair = {pair:?}");
    println!("  (1, 2) < (1, 3) ? {}(按字典序比较)", (1, 2) < (1, 3));
    let (t1, t2) = ((1, "a"), (1, "a"));
    println!("  (1, \"a\") == (1, \"a\") ? {}", t1 == t2);
    let (mut a, mut b) = (1, 2);
    (a, b) = (b, a); // 解构赋值:不用临时变量就能交换
    println!("  交换后 a={a}, b={b}");

    println!("[步骤3] 单元类型 ()");
    let unit = ();
    #[allow(clippy::let_unit_value)] // 故意把 () 绑定到变量,演示它是个“值”
    let ret = do_nothing();
    println!(
        "  unit = {unit:?}, do_nothing() 的返回值 = {ret:?}, size_of::<()>() = {}",
        size_of::<()>()
    );
    println!("  只有一个元素的元组要写逗号:(5,) 是元组,(5) 只是加了括号的 5");
    let one = (5,);
    println!(
        "  (5,) = {one:?}, 类型 {}",
        std::any::type_name_of_val(&one)
    );

    println!("[步骤4] 数组:固定长度,类型相同");
    let a = [1, 2, 3, 4, 5];
    let months = ["一月", "二月", "三月"];
    let typed: [i32; 5] = [1, 2, 3, 4, 5]; // 类型标注:[元素类型; 长度]
    let threes = [3; 5]; // 5 个 3
    println!("  a = {a:?}  months = {months:?}  typed = {typed:?}  threes = {threes:?}");
    println!("  a[0] = {}, a[4] = {}, a.len() = {}", a[0], a[4], a.len());
    println!(
        "  size_of_val(&a) = {} 字节(5 × i32 = 20,数组直接内联在栈上)",
        size_of_val(&a)
    );
    let mut grid = [[0_u8; 3]; 2]; // 2 行 3 列的二维数组
    grid[1][2] = 7;
    println!("  二维数组 grid = {grid:?}");
    let (arr1, arr2) = ([1, 2, 3], [1, 2, 3]);
    println!(
        "  [1, 2, 3] == [1, 2, 3] ? {}(数组可以直接比较)",
        arr1 == arr2
    );
    println!("  不同长度是不同类型:[i32; 3] 与 [i32; 4] 不能互相赋值");

    println!("[步骤5] 数组常用方法");
    println!("  a.contains(&3) = {}", a.contains(&3));
    println!("  a.iter().sum::<i32>() = {}", a.iter().sum::<i32>());
    println!(
        "  a.map(|x| x * x) = {:?}(数组自带 map,返回新数组)",
        a.map(|x| x * x)
    );
    println!("  a.first() = {:?}, a.last() = {:?}", a.first(), a.last());
    let mut sorted = [5, 3, 9, 1];
    sorted.sort();
    println!("  排序后 = {sorted:?}");
    sorted.reverse();
    println!("  反转后 = {sorted:?}");
    println!("  逐个遍历(按值):");
    for n in a {
        // 2021 起 `for n in a` 按值遍历数组
        print!("    {n}");
    }
    println!();

    println!("[步骤6] 越界访问:get 返回 Option,[] 越界会 panic");
    // 让下标成为“运行期才知道”的值,编译器才不会在编译期就拦下
    let idx = std::env::args().count() + 9; // 通常是 10
    println!("  a.get({idx}) = {:?}(安全)", a.get(idx));
    if want_panic {
        println!("  即将执行 a[{idx}] ……");
        let v = a[idx];
        println!("  不会打印这行:{v}");
    } else {
        println!(
            "  (加 `-- --panic` 运行,亲眼看越界 panic:index out of bounds: the len is 5 but the index is {idx})"
        );
    }

    println!("[步骤7] 切片入门:数组的一段视图 &[T]");
    let s = &a[1..4]; // 下标 1,2,3
    println!("  &a[1..4] = {s:?}  长度 {}", s.len());
    println!(
        "  &a[..2] = {:?}  &a[3..] = {:?}  &a[..] = {:?}",
        &a[..2],
        &a[3..],
        &a[..]
    );
    println!("  &a[1..=3] = {:?}(含右端点)", &a[1..=3]);
    println!(
        "  切片本身是“指针 + 长度”:size_of::<&[i32]>() = {} 字节(胖指针)",
        size_of::<&[i32]>()
    );
    println!(
        "  数组可以自动当切片传给函数:min_max(&a) = {:?}",
        min_max(&a)
    );

    println!("[步骤8] 数组 / 元组的 Debug 美化输出 {{:#?}}");
    println!("{:#?}", (1, [2, 3], "four"));
}
