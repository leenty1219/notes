//! 递归下降解析器（recursive descent）。每条文法规则对应一个函数：
//!
//! ```text
//! stmt   := "let" IDENT "=" expr | expr
//! expr   := term   (("+" | "-") term)*          左结合
//! term   := unary  (("*" | "/" | "%") unary)*   左结合
//! unary  := "-" unary | power
//! power  := atom ("^" unary)?                   右结合；-2^2 = -(2^2)
//! atom   := NUMBER | IDENT "(" args? ")" | IDENT | "(" expr ")"
//! ```
//!
//! 优先级是"文法分层"的自然结果：越靠近原子的规则优先级越高。

use crate::ast::{BinOp, Expr, Stmt};
use crate::error::{CalcError, Result};
use crate::lexer::{Spanned, Token, tokenize};

pub struct Parser {
    tokens: Vec<Spanned>,
    cur: usize,
}

pub fn parse(src: &str) -> Result<Stmt> {
    let mut p = Parser {
        tokens: tokenize(src)?,
        cur: 0,
    };
    let stmt = p.stmt()?;
    // 整个输入必须被消费完，否则 `1 2` 会被默默接受
    p.expect_eof()?;
    Ok(stmt)
}

impl Parser {
    fn peek(&self) -> &Token {
        &self.tokens[self.cur].token
    }
    fn pos(&self) -> usize {
        self.tokens[self.cur].pos
    }
    fn bump(&mut self) -> Spanned {
        let t = self.tokens[self.cur].clone();
        if self.cur + 1 < self.tokens.len() {
            self.cur += 1; // 停在 Eof 上，不越界
        }
        t
    }
    fn unexpected(&self, expected: &'static str) -> CalcError {
        match self.peek() {
            Token::Eof => CalcError::UnexpectedEof { expected },
            t => CalcError::UnexpectedToken {
                found: t.to_string(),
                expected,
                pos: self.pos(),
            },
        }
    }
    fn expect(&mut self, want: Token, expected: &'static str) -> Result<()> {
        if *self.peek() == want {
            self.bump();
            Ok(())
        } else {
            Err(self.unexpected(expected))
        }
    }
    fn expect_eof(&self) -> Result<()> {
        if matches!(self.peek(), Token::Eof) {
            Ok(())
        } else {
            Err(self.unexpected("运算符或输入结束"))
        }
    }

    fn stmt(&mut self) -> Result<Stmt> {
        // 前瞻两个 token：`let` 后跟标识符
        if let Token::Ident(kw) = self.peek()
            && kw == "let"
        {
            self.bump();
            let name = match self.bump() {
                Spanned {
                    token: Token::Ident(n),
                    ..
                } => n,
                Spanned {
                    token: Token::Eof, ..
                } => {
                    return Err(CalcError::UnexpectedEof {
                        expected: "变量名"
                    });
                }
                Spanned { token, pos } => {
                    return Err(CalcError::UnexpectedToken {
                        found: token.to_string(),
                        expected: "变量名",
                        pos,
                    });
                }
            };
            self.expect(Token::Assign, "`=`")?;
            let value = self.expr()?;
            return Ok(Stmt::Let(name, value));
        }
        Ok(Stmt::Expr(self.expr()?))
    }

    fn expr(&mut self) -> Result<Expr> {
        let mut lhs = self.term()?;
        loop {
            let op = match self.peek() {
                Token::Plus => BinOp::Add,
                Token::Minus => BinOp::Sub,
                _ => break,
            };
            self.bump();
            let rhs = self.term()?;
            lhs = Expr::Binary {
                op,
                lhs: Box::new(lhs),
                rhs: Box::new(rhs),
            };
        }
        Ok(lhs)
    }

    fn term(&mut self) -> Result<Expr> {
        let mut lhs = self.unary()?;
        loop {
            let op = match self.peek() {
                Token::Star => BinOp::Mul,
                Token::Slash => BinOp::Div,
                Token::Percent => BinOp::Rem,
                _ => break,
            };
            self.bump();
            let rhs = self.unary()?;
            lhs = Expr::Binary {
                op,
                lhs: Box::new(lhs),
                rhs: Box::new(rhs),
            };
        }
        Ok(lhs)
    }

    fn unary(&mut self) -> Result<Expr> {
        if matches!(self.peek(), Token::Minus) {
            self.bump();
            return Ok(Expr::Neg(Box::new(self.unary()?)));
        }
        self.power()
    }

    fn power(&mut self) -> Result<Expr> {
        let base = self.atom()?;
        if matches!(self.peek(), Token::Caret) {
            self.bump();
            // 指数递归调用 unary：右结合，且允许 2 ^ -1
            let exp = self.unary()?;
            return Ok(Expr::Binary {
                op: BinOp::Pow,
                lhs: Box::new(base),
                rhs: Box::new(exp),
            });
        }
        Ok(base)
    }

    fn atom(&mut self) -> Result<Expr> {
        match self.peek().clone() {
            Token::Num(n) => {
                self.bump();
                Ok(Expr::Num(n))
            }
            Token::Ident(name) => {
                self.bump();
                if matches!(self.peek(), Token::LParen) {
                    self.bump();
                    let args = self.args()?;
                    Ok(Expr::Call { name, args })
                } else {
                    Ok(Expr::Var(name))
                }
            }
            Token::LParen => {
                self.bump();
                let e = self.expr()?;
                self.expect(Token::RParen, "`)`")?;
                Ok(e)
            }
            _ => Err(self.unexpected("数字、变量或 `(`")),
        }
    }

    /// 已经吃掉了 `(`；解析到 `)` 为止
    fn args(&mut self) -> Result<Vec<Expr>> {
        let mut args = Vec::new();
        if matches!(self.peek(), Token::RParen) {
            self.bump();
            return Ok(args);
        }
        loop {
            args.push(self.expr()?);
            match self.peek() {
                Token::Comma => {
                    self.bump();
                }
                Token::RParen => {
                    self.bump();
                    return Ok(args);
                }
                _ => return Err(self.unexpected("`,` 或 `)`")),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 解析后用 Display 打印，检查结构（Display 会按优先级加括号）
    fn show(s: &str) -> String {
        parse(s).unwrap().to_string()
    }

    #[test]
    fn precedence() {
        assert_eq!(show("1 + 2 * 3"), "1 + 2 * 3");
        assert_eq!(show("(1 + 2) * 3"), "(1 + 2) * 3");
        assert_eq!(show("((1))"), "1");
    }

    #[test]
    fn left_assoc() {
        // 1 - 2 - 3 必须是 (1-2)-3，所以打印回来不应该多出括号；而 1-(2-3) 需要括号
        assert_eq!(show("1 - 2 - 3"), "1 - 2 - 3");
        assert_eq!(show("1 - (2 - 3)"), "1 - (2 - 3)");
    }

    #[test]
    fn right_assoc_pow() {
        assert_eq!(show("2 ^ 3 ^ 2"), "2 ^ 3 ^ 2");
        assert_eq!(show("(2 ^ 3) ^ 2"), "(2 ^ 3) ^ 2");
    }

    #[test]
    fn unary_minus() {
        assert_eq!(show("-2 ^ 2"), "-2 ^ 2"); // 即 -(2^2)
        assert!(matches!(parse("-2 ^ 2").unwrap(), Stmt::Expr(Expr::Neg(_))));
        assert_eq!(show("2 ^ -1"), "2 ^ (-1)"); // Display 给负指数加括号，更易读
        assert_eq!(show("--3"), "--3");
    }

    #[test]
    fn calls_and_let() {
        assert_eq!(show("max(1, 2 + 3, x)"), "max(1, 2 + 3, x)");
        assert_eq!(show("pi()"), "pi()");
        assert_eq!(show("let r = 2 * 3"), "let r = 2 * 3");
    }

    #[test]
    fn errors() {
        assert!(matches!(parse("1 +"), Err(CalcError::UnexpectedEof { .. })));
        assert!(matches!(
            parse("(1 + 2"),
            Err(CalcError::UnexpectedEof { .. })
        ));
        assert!(matches!(
            parse("1 2"),
            Err(CalcError::UnexpectedToken { pos: 3, .. })
        ));
        assert!(matches!(
            parse("let = 3"),
            Err(CalcError::UnexpectedToken { .. })
        ));
        assert!(matches!(
            parse("f(1 2)"),
            Err(CalcError::UnexpectedToken { .. })
        ));
        assert!(matches!(
            parse(")"),
            Err(CalcError::UnexpectedToken { pos: 1, .. })
        ));
    }
}
