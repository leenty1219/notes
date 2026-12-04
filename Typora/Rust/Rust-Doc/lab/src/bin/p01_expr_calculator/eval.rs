//! 求值器：对 AST 做模式匹配。重点看 `call` 里怎样用"切片模式 + 字符串字面量模式"分派内建函数。

use crate::ast::{BinOp, Expr, Stmt, fmt_num};
use crate::error::{CalcError, Result};
use std::collections::HashMap;

pub struct Env {
    vars: HashMap<String, f64>,
}

impl Default for Env {
    fn default() -> Self {
        let vars = HashMap::from([
            ("pi".to_string(), std::f64::consts::PI),
            ("e".to_string(), std::f64::consts::E),
        ]);
        Env { vars }
    }
}

impl Env {
    /// 执行一条语句，返回要给用户看的文本
    pub fn run(&mut self, stmt: &Stmt) -> Result<String> {
        match stmt {
            Stmt::Let(name, e) => {
                let v = self.eval(e)?;
                self.vars.insert(name.clone(), v);
                Ok(format!("{name} = {}", fmt_num(v)))
            }
            Stmt::Expr(e) => Ok(fmt_num(self.eval(e)?)),
        }
    }

    pub fn eval(&self, e: &Expr) -> Result<f64> {
        match e {
            Expr::Num(n) => Ok(*n),
            Expr::Var(name) => self
                .vars
                .get(name)
                .copied()
                .ok_or_else(|| CalcError::UnknownVariable(name.clone())),
            Expr::Neg(inner) => Ok(-self.eval(inner)?),
            Expr::Binary { op, lhs, rhs } => {
                let (a, b) = (self.eval(lhs)?, self.eval(rhs)?);
                match (op, b) {
                    // 带 guard 的模式：除数为 0 单独成错误
                    (BinOp::Div | BinOp::Rem, 0.0) => Err(CalcError::DivisionByZero),
                    (BinOp::Add, _) => Ok(a + b),
                    (BinOp::Sub, _) => Ok(a - b),
                    (BinOp::Mul, _) => Ok(a * b),
                    (BinOp::Div, _) => Ok(a / b),
                    (BinOp::Rem, _) => Ok(a % b),
                    (BinOp::Pow, _) => Ok(a.powf(b)),
                }
            }
            Expr::Call { name, args } => {
                let vals = args
                    .iter()
                    .map(|a| self.eval(a))
                    .collect::<Result<Vec<_>>>()?;
                call(name, &vals)
            }
        }
    }
}

fn arity(name: &str, expected: &'static str, got: usize) -> CalcError {
    CalcError::WrongArity {
        name: name.to_string(),
        expected,
        got,
    }
}

fn call(name: &str, args: &[f64]) -> Result<f64> {
    match (name, args) {
        // 一元函数：[x] 精确匹配一个参数
        ("sqrt", [x]) if *x < 0.0 => Err(CalcError::Domain {
            func: "sqrt",
            arg: *x,
        }),
        ("sqrt", [x]) => Ok(x.sqrt()),
        ("abs", [x]) => Ok(x.abs()),
        ("sin", [x]) => Ok(x.sin()),
        ("cos", [x]) => Ok(x.cos()),
        ("ln", [x]) if *x <= 0.0 => Err(CalcError::Domain {
            func: "ln",
            arg: *x,
        }),
        ("ln", [x]) => Ok(x.ln()),
        ("floor", [x]) => Ok(x.floor()),
        ("pow", [a, b]) => Ok(a.powf(*b)),
        // 变长：[first, rest @ ..] 至少一个
        ("max", [first, rest @ ..]) => Ok(rest.iter().fold(*first, |m, x| m.max(*x))),
        ("min", [first, rest @ ..]) => Ok(rest.iter().fold(*first, |m, x| m.min(*x))),
        ("sum", xs) => Ok(xs.iter().sum()),
        // 已知函数名但参数个数不对
        ("sqrt" | "abs" | "sin" | "cos" | "ln" | "floor", a) => Err(arity(name, "1", a.len())),
        ("pow", a) => Err(arity(name, "2", a.len())),
        ("max" | "min", a) => Err(arity(name, "至少 1", a.len())),
        _ => Err(CalcError::UnknownFunction(name.to_string())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::parse;

    fn run(env: &mut Env, s: &str) -> Result<String> {
        env.run(&parse(s)?)
    }
    fn calc(s: &str) -> Result<String> {
        run(&mut Env::default(), s)
    }

    #[test]
    fn arithmetic() {
        assert_eq!(calc("1 + 2 * 3").unwrap(), "7");
        assert_eq!(calc("(1 + 2) * 3").unwrap(), "9");
        assert_eq!(calc("10 / 4").unwrap(), "2.5");
        assert_eq!(calc("10 % 4").unwrap(), "2");
        assert_eq!(calc("2 ^ 3 ^ 2").unwrap(), "512");
        assert_eq!(calc("-2 ^ 2").unwrap(), "-4");
        assert_eq!(calc("2 ^ -1").unwrap(), "0.5");
        assert_eq!(calc("1 - 2 - 3").unwrap(), "-4");
    }

    #[test]
    fn variables() {
        let mut env = Env::default();
        assert_eq!(run(&mut env, "let x = 3").unwrap(), "x = 3");
        assert_eq!(run(&mut env, "x * x + 1").unwrap(), "10");
        assert_eq!(
            run(&mut env, "y"),
            Err(CalcError::UnknownVariable("y".into()))
        );
        assert_eq!(run(&mut env, "floor(pi)").unwrap(), "3");
    }

    #[test]
    fn functions() {
        assert_eq!(calc("sqrt(16)").unwrap(), "4");
        assert_eq!(calc("max(1, 9, 3)").unwrap(), "9");
        assert_eq!(calc("min(4, 2)").unwrap(), "2");
        assert_eq!(calc("sum()").unwrap(), "0");
        assert_eq!(calc("sum(1, 2, 3)").unwrap(), "6");
        assert_eq!(calc("pow(2, 10)").unwrap(), "1024");
    }

    #[test]
    fn eval_errors() {
        assert_eq!(calc("1 / 0"), Err(CalcError::DivisionByZero));
        assert_eq!(calc("5 % 0"), Err(CalcError::DivisionByZero));
        assert_eq!(
            calc("sqrt(-1)"),
            Err(CalcError::Domain {
                func: "sqrt",
                arg: -1.0
            })
        );
        assert!(matches!(
            calc("sqrt(1, 2)"),
            Err(CalcError::WrongArity { got: 2, .. })
        ));
        assert!(matches!(
            calc("max()"),
            Err(CalcError::WrongArity { got: 0, .. })
        ));
        assert_eq!(
            calc("foo(1)"),
            Err(CalcError::UnknownFunction("foo".into()))
        );
    }

    #[test]
    fn error_messages_are_human_readable() {
        assert_eq!(calc("1 / 0").unwrap_err().to_string(), "除以零");
        assert_eq!(
            calc("1 +").unwrap_err().to_string(),
            "输入意外结束，期望 数字、变量或 `(`"
        );
    }
}
