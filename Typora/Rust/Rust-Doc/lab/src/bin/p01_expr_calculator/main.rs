//! # p01_expr_calculator：表达式计算器（旗舰迷你项目：词法 → 语法 → AST → 求值）
//!
//! 运行：
//! - `cargo run -p lab --bin p01_expr_calculator`            跑内置示例（非交互）
//! - `cargo run -p lab --bin p01_expr_calculator -- --repl`  交互模式（输入 `quit` 退出）
//! - `cargo run -p lab --bin p01_expr_calculator -- "1 + 2 * 3"`  直接算命令行里的表达式
//! - `cargo test -p lab --bin p01_expr_calculator`           跑内部单元测试
//!
//! 文件地图（建议按这个顺序读）：
//! 1. `error.rs`  自定义错误枚举 `CalcError`：Display + `std::error::Error`
//! 2. `lexer.rs`  字符串 → `Vec<Token>`（`Peekable` 迭代器 + 模式匹配）
//! 3. `ast.rs`    `Expr` 用 `Box` 递归；`Display` 按优先级打印回源码
//! 4. `parser.rs` 递归下降：每条文法规则一个函数，优先级/结合性来自"分层"
//! 5. `eval.rs`   对 AST 做 `match`，内建函数用切片模式分派
//!
//! 观察：示例中每一行都会打印 解析出的 AST 重新打印（规范化）的样子 与结果；错误行打印人类可读的错误。
//!
//! 试着改改：
//! 1. 在 `ast.rs` 的 `Expr` 里加一个变体（例如 `Factorial`），所有 `match` 都会报 E0004，编译器带你改完全部位置。
//! 2. 在 `parser.rs::power` 里把 `self.unary()` 改成 `self.atom()`：看 `2 ^ -1` 与 `2 ^ 3 ^ 2` 的行为怎么变（测试会失败）。
//! 3. 给 `BinOp` 加 `Pow` 以外的新运算符（如 `//` 整除）：需要改 lexer、parser、eval 三处。
//! 4. 把 `Box<Expr>` 改成 `Expr`：E0072（递归类型大小无限）。

mod ast;
mod error;
mod eval;
mod lexer;
mod parser;

use eval::Env;
use std::io::{self, BufRead, Write};

fn run_line(env: &mut Env, line: &str, verbose: bool) {
    match parser::parse(line) {
        Ok(stmt) => {
            if verbose {
                println!("  AST     : {stmt:?}");
                println!("  规范化  : {stmt}");
                // 或模式 + let：两个变体都绑定同名 e，且类型一致，所以是不可反驳的
                let (ast::Stmt::Expr(e) | ast::Stmt::Let(_, e)) = &stmt;
                println!("  节点数  : {}", e.node_count());
            }
            match env.run(&stmt) {
                Ok(out) => println!("  = {out}"),
                Err(e) => println!("  求值错误: {e}"),
            }
        }
        Err(e) => println!("  解析错误: {e}"),
    }
}

fn repl() -> io::Result<()> {
    let mut env = Env::default();
    let stdin = io::stdin();
    loop {
        print!("> ");
        io::stdout().flush()?;
        let mut line = String::new();
        if stdin.lock().read_line(&mut line)? == 0 {
            break; // EOF
        }
        match line.trim() {
            "" => continue,
            "quit" | "exit" => break,
            l => run_line(&mut env, l, false),
        }
    }
    Ok(())
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [flag] if flag == "--repl" => {
            if let Err(e) = repl() {
                eprintln!("IO 错误: {e}");
            }
        }
        [] => {
            println!("== 内置示例（--repl 进入交互模式）==");
            let mut env = Env::default();
            let samples = [
                "1 + 2 * 3",
                "(1 + 2) * 3",
                "2 ^ 3 ^ 2",
                "-2 ^ 2",
                "10 / 4 - 1",
                "let r = 2",
                "pi * r ^ 2",
                "max(1, 2 + 3, sqrt(16))",
                "1 / (r - 2)",
                "sqrt(-4)",
                "foo(1)",
                "1 +",
                "2 $ 3",
                "(1 + 2",
                "1 2",
                "z + 1",
            ];
            for s in samples {
                println!("> {s}");
                run_line(&mut env, s, true);
            }
        }
        exprs => {
            let mut env = Env::default();
            for e in exprs {
                println!("> {e}");
                run_line(&mut env, e, false);
            }
        }
    }
}
