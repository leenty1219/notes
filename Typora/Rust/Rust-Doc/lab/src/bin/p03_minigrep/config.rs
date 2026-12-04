//! 命令行参数 -> `Config`。解析失败返回 `Err`，由 main 决定怎么展示。

use std::env;

pub struct Config {
    pub query: String,
    pub file_path: String,
    pub ignore_case: bool,
}

impl Config {
    /// `args` 的第一个元素是程序名，跳过它。
    /// 支持：`[-i|--ignore-case] <query> <file>`；环境变量 `IGNORE_CASE` 存在即开启忽略大小写。
    pub fn build(mut args: impl Iterator<Item = String>) -> Result<Config, &'static str> {
        args.next(); // 程序名

        // 环境变量只看“是否设置”，值是什么不重要（和书里的写法一致）
        let mut ignore_case = env::var("IGNORE_CASE").is_ok();
        let mut positional: Vec<String> = Vec::new();

        for arg in args {
            match arg.as_str() {
                "-i" | "--ignore-case" => ignore_case = true,
                _ => positional.push(arg),
            }
        }

        let mut positional = positional.into_iter();
        let Some(query) = positional.next() else {
            return Err("Didn't get a query string");
        };
        let Some(file_path) = positional.next() else {
            return Err("Didn't get a file path");
        };
        if positional.next().is_some() {
            return Err("Too many arguments");
        }

        Ok(Config {
            query,
            file_path,
            ignore_case,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> impl Iterator<Item = String> {
        list.iter()
            .map(|s| s.to_string())
            .collect::<Vec<_>>()
            .into_iter()
    }

    #[test]
    fn builds_from_two_args() {
        let c = Config::build(args(&["prog", "to", "poem.txt"])).unwrap();
        assert_eq!(c.query, "to");
        assert_eq!(c.file_path, "poem.txt");
    }

    #[test]
    fn flag_i_enables_ignore_case_in_any_position() {
        let c = Config::build(args(&["prog", "-i", "to", "poem.txt"])).unwrap();
        assert!(c.ignore_case);
        let c = Config::build(args(&["prog", "to", "poem.txt", "--ignore-case"])).unwrap();
        assert!(c.ignore_case);
    }

    #[test]
    fn missing_arguments_are_errors() {
        assert_eq!(
            Config::build(args(&["prog"])).err(),
            Some("Didn't get a query string")
        );
        assert_eq!(
            Config::build(args(&["prog", "to"])).err(),
            Some("Didn't get a file path")
        );
        assert_eq!(
            Config::build(args(&["prog", "a", "b", "c"])).err(),
            Some("Too many arguments")
        );
    }
}
