//! # c01_hello_anatomy:Hello World 逐行拆解 + print 家族
//!
//! 运行:`cargo run -p lab --bin c01_hello_anatomy`
//!
//! 对应文档:docs/ch01-getting-started.md(“Hello, World!”一节)
//!
//! ## 观察什么
//! - 输出里 `[步骤N]` 的标记和下面 `main` 里的注释一一对应。
//! - `println!` 写到 stdout,`eprintln!` 写到 stderr。终端里两者混在一起,
//!   但重定向后能分开看:
//!   `cargo run -p lab --bin c01_hello_anatomy 2>/dev/null`(只剩 stdout)
//!   `cargo run -p lab --bin c01_hello_anatomy 1>/dev/null`(只剩 stderr)
//! - `print!` 不换行,所以同一行里能拼出 "Rust 很有趣"。
//!
//! ## 试着改改
//! 1. 把第一个 `println!` 的 `!` 删掉,变成 `println("...")`。
//!    预期:`error[E0423]: expected function, found macro `println``。
//!    这就是“`!` 代表宏”的直接证据:函数和宏在编译器眼里是两种名字。
//! 2. 删掉某一行末尾的分号。语句 `println!(..)` 末尾没分号时,如果它不是最后一行,
//!    会得到 `error: expected `;`, found ...`。
//! 3. 把 `fn main()` 改成 `fn mian()`。预期:`error[E0601]: `main` function not found in crate `c01_hello_anatomy``。
//! 4. 在 `println!` 的格式串里写 `{}` 却不给参数。预期:`error: 1 positional argument in format string, but no arguments were given`。
//! 5. 把缩进从 4 个空格改成 tab,再运行 `cargo fmt -p lab`(只会动你自己的文件前先备份),
//!    看 rustfmt 怎么把它改回去。

// `fn` 声明函数。`main` 是约定的入口名,没有参数,返回 `()`(单元类型,相当于“什么都没有”)。
fn main() {
    // [步骤1] 最常用的:println! —— 末尾自动加换行,写 stdout。
    // 注意名字后面的 `!`:这是宏调用,不是函数调用。
    println!("[步骤1] Hello, world!");

    // [步骤2] print! 不加换行。三次调用拼成一行,最后用 println!() 补一个换行。
    print!("[步骤2] Rust ");
    print!("很");
    print!("有趣");
    println!(); // 不带参数的 println!() 只输出一个换行

    // [步骤3] eprintln! 写到 stderr。日志、错误信息应该走这里,
    // 这样用户用 `> out.txt` 重定向时,错误信息不会混进数据里。
    eprintln!("[步骤3] 我是 stderr 输出(用 2>/dev/null 可以把我藏起来)");

    // [步骤4] 一次调用里的多个占位符。`{}` 按顺序取参数。
    println!("[步骤4] {} + {} = {}", 1, 2, 1 + 2);

    // [步骤5] 字符串字面量本身可以跨行,换行和缩进都会原样保留……
    println!(
        "[步骤5] 第一行
        第二行(前面的空格也会被输出)"
    );

    // [步骤6] ……除非行尾写反斜杠 `\`:它会吞掉换行和下一行开头的空白。
    // 写很长的提示语时很常用。
    println!(
        "[步骤6] 这是一句很长的话,\
         我被拆成了两行源码,但输出还是一行。"
    );

    // [步骤7] 转义:\n 换行,\t 制表符,\" 引号,\\ 反斜杠。
    println!("[步骤7] 制表符\t后面 | 引号 \" | 反斜杠 \\");

    // [步骤8] 原始字符串 r"..." 里没有转义,适合写正则、Windows 路径。
    // 内容里要出现双引号时,用 r#"..."# 包起来。
    println!(r"[步骤8] 路径 C:\Users\me\new 里的 \n 不会换行");
    println!(r#"[步骤8] 带引号的原始字符串:"hello""#);

    // [步骤9] 要输出字面的花括号,写两个:{{ 和 }}。
    println!("[步骤9] 字面花括号:{{}} 和 {{x}},占位符:{}", 42);

    // [步骤10] 宏返回值是 (),所以 main 的最后一个表达式(没有分号时)也是 ()。
    // 这里故意把最后一句写成“不带分号”,编译照样通过,效果和带分号一样。
    println!("[步骤10] main 结束,进程退出码是 0")
}
