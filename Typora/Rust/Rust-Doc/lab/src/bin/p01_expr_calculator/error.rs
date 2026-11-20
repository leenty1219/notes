//! 自定义错误类型：每种失败一个变体，带上位置信息，Display 给人看。

use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub enum CalcError {
    /// 词法错误：遇到不认识的字符
    UnexpectedChar {
        ch: char,
        pos: usize,
    },
    /// 词法错误：数字写坏了，如 `1.2.3`
    InvalidNumber {
        text: String,
        pos: usize,
    },
    /// 语法错误：期望 A，却看到了 B
    UnexpectedToken {
        found: String,
        expected: &'static str,
        pos: usize,
    },
    /// 语法错误：输入突然结束
    UnexpectedEof {
        expected: &'static str,
    },
    /// 求值错误
    DivisionByZero,
    UnknownVariable(String),
    UnknownFunction(String),
    WrongArity {
        name: String,
        expected: &'static str,
        got: usize,
    },
    Domain {
        func: &'static str,
        arg: f64,
    },
}

impl fmt::Display for CalcError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        use CalcError::*;
        match self {
            UnexpectedChar { ch, pos } => write!(f, "第 {pos} 列有不认识的字符 {ch:?}"),
            InvalidNumber { text, pos } => write!(f, "第 {pos} 列的数字 {text:?} 写法不对"),
            UnexpectedToken {
                found,
                expected,
                pos,
            } => {
                write!(f, "第 {pos} 列：期望 {expected}，却遇到 {found}")
            }
            UnexpectedEof { expected } => write!(f, "输入意外结束，期望 {expected}"),
            DivisionByZero => write!(f, "除以零"),
            UnknownVariable(v) => write!(f, "未定义的变量 {v}"),
            UnknownFunction(n) => write!(f, "未知函数 {n}"),
            WrongArity {
                name,
                expected,
                got,
            } => {
                write!(f, "函数 {name} 需要 {expected} 个参数，给了 {got} 个")
            }
            Domain { func, arg } => write!(f, "{func}({arg}) 超出定义域"),
        }
    }
}

// 实现 std::error::Error 后，就能 `Box<dyn Error>`、`?` 转换、配合 anyhow 使用
impl std::error::Error for CalcError {}

pub type Result<T> = std::result::Result<T, CalcError>;
