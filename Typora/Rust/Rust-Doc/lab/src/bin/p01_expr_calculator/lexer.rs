//! 词法分析：把字符串切成 Token。用 `Peekable<CharIndices>` 做一个字符的前瞻。

use crate::error::{CalcError, Result};
use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    Num(f64),
    Ident(String),
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    Caret,
    LParen,
    RParen,
    Comma,
    Assign,
    Eof,
}

impl fmt::Display for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Token::Num(n) => write!(f, "数字 {n}"),
            Token::Ident(s) => write!(f, "标识符 {s}"),
            Token::Plus => f.write_str("`+`"),
            Token::Minus => f.write_str("`-`"),
            Token::Star => f.write_str("`*`"),
            Token::Slash => f.write_str("`/`"),
            Token::Percent => f.write_str("`%`"),
            Token::Caret => f.write_str("`^`"),
            Token::LParen => f.write_str("`(`"),
            Token::RParen => f.write_str("`)`"),
            Token::Comma => f.write_str("`,`"),
            Token::Assign => f.write_str("`=`"),
            Token::Eof => f.write_str("输入结束"),
        }
    }
}

/// 带位置的 Token（pos 是 1 开始的列号，按字符计）
#[derive(Debug, Clone, PartialEq)]
pub struct Spanned {
    pub token: Token,
    pub pos: usize,
}

pub fn tokenize(src: &str) -> Result<Vec<Spanned>> {
    let mut out = Vec::new();
    let mut chars = src.char_indices().map(|(_, c)| c).enumerate().peekable();
    while let Some(&(i, c)) = chars.peek() {
        let pos = i + 1;
        match c {
            c if c.is_whitespace() => {
                chars.next();
            }
            // 数字：整数、小数、科学计数法由 f64::from_str 校验
            '0'..='9' | '.' => {
                let mut text = String::new();
                while let Some(&(_, d)) = chars.peek() {
                    if d.is_ascii_digit() || d == '.' {
                        text.push(d);
                        chars.next();
                    } else {
                        break;
                    }
                }
                let n = text
                    .parse::<f64>()
                    .map_err(|_| CalcError::InvalidNumber { text, pos })?;
                out.push(Spanned {
                    token: Token::Num(n),
                    pos,
                });
            }
            c if c.is_alphabetic() || c == '_' => {
                let mut name = String::new();
                while let Some(&(_, d)) = chars.peek() {
                    if d.is_alphanumeric() || d == '_' {
                        name.push(d);
                        chars.next();
                    } else {
                        break;
                    }
                }
                out.push(Spanned {
                    token: Token::Ident(name),
                    pos,
                });
            }
            _ => {
                let token = match c {
                    '+' => Token::Plus,
                    '-' => Token::Minus,
                    '*' => Token::Star,
                    '/' => Token::Slash,
                    '%' => Token::Percent,
                    '^' => Token::Caret,
                    '(' => Token::LParen,
                    ')' => Token::RParen,
                    ',' => Token::Comma,
                    '=' => Token::Assign,
                    other => return Err(CalcError::UnexpectedChar { ch: other, pos }),
                };
                chars.next();
                out.push(Spanned { token, pos });
            }
        }
    }
    out.push(Spanned {
        token: Token::Eof,
        pos: src.chars().count() + 1,
    });
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(s: &str) -> Vec<Token> {
        tokenize(s).unwrap().into_iter().map(|t| t.token).collect()
    }

    #[test]
    fn basic_tokens() {
        assert_eq!(
            kinds("1+2"),
            vec![Token::Num(1.0), Token::Plus, Token::Num(2.0), Token::Eof]
        );
    }

    #[test]
    fn idents_and_floats() {
        assert_eq!(
            kinds("x_1 * 2.5"),
            vec![
                Token::Ident("x_1".into()),
                Token::Star,
                Token::Num(2.5),
                Token::Eof
            ]
        );
    }

    #[test]
    fn bad_char() {
        assert_eq!(
            tokenize("1 $ 2"),
            Err(CalcError::UnexpectedChar { ch: '$', pos: 3 })
        );
    }

    #[test]
    fn bad_number() {
        assert!(matches!(
            tokenize("1.2.3"),
            Err(CalcError::InvalidNumber { .. })
        ));
    }
}
