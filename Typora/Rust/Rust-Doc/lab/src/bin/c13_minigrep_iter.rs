//! # c13_minigrep_iter：用迭代器改造 minigrep（官方 13.3：去掉 clone、用适配器改写 search）
//!
//! 运行：`cargo run -p lab --bin c13_minigrep_iter`
//! 测试：`cargo test -p lab --bin c13_minigrep_iter`
//!
//! 这是一个自包含的“前后对比”：所有输入都来自内存文本，不读文件、不读真实命令行。
//! 完整的命令行版 minigrep 在 `lab/src/bin/p03_minigrep/`（第 12 章）。
//!
//! 观察：
//! - 步骤 1：`Config::build_v1`（切片 + 下标 + `clone`）与 `Config::build_v2`（`impl Iterator<Item = String>` + `next()`）
//!   得到完全相同的结果，但 v2 没有任何 `clone`：String 的所有权直接从迭代器“搬”进 Config。
//! - 步骤 2：`search_v1`（for + push）与 `search_v2`（filter + collect）输出一致。
//! - 步骤 3：把 `search` 改成返回 `impl Iterator`（惰性）：用 `inspect` 观察“找到一行就能处理一行”。
//! - 步骤 4：大小写不敏感版本 `search_case_insensitive` 同样的改写。
//! - 步骤 5：用 `count` 对比两种写法实际调用的次数（结果相同）。
//!
//! ## 试着改改
//! 1. 在 `build_v2b` 里把 `args.next().ok_or("...")?` 的 `?` 删掉：E0308（`Option`/`Result` 类型不匹配，赋给 `query` 的变成 `Result<String, _>`）。
//! 2. 把 `search_v3_lazy` 的返回类型 `impl Iterator<Item = &'a str>` 改成 `Vec<&str>` 但不调用 `collect`：E0308。
//! 3. 删掉 `search_v1` 里签名的 `'a`：E0106（返回值的生命周期不明确，`query` 和 `contents` 都是引用）。
//! 4. 把 `Config::build_v2` 的参数改成 `args: &mut impl Iterator<Item = String>`，调用处也要改成 `&mut iter`：体会所有权 vs 借用。

use std::env;

/// 配置：拥有自己的 String（不借用 args）。
#[derive(Debug, PartialEq)]
struct Config {
    query: String,
    file_path: String,
    ignore_case: bool,
}

impl Config {
    /// 之前（官方 Listing 13-17）：接收切片，用下标取值，必须 clone 才能拥有。
    fn build_v1(args: &[String], ignore_case: bool) -> Result<Config, &'static str> {
        if args.len() < 3 {
            return Err("not enough arguments");
        }
        let query = args[1].clone(); // clone：多一次堆分配 + 复制
        let file_path = args[2].clone(); // clone
        Ok(Config {
            query,
            file_path,
            ignore_case,
        })
    }

    /// 之后（官方 Listing 13-20）：直接接收迭代器的所有权。
    /// `mut args`：调用 `next()` 需要可变；`impl Iterator<Item = String>`：`env::args()` 就是这种类型。
    /// 字符串从迭代器里“移”出来放进 Config，没有 clone。
    fn build_v2(
        mut args: impl Iterator<Item = String>,
        ignore_case: bool,
    ) -> Result<Config, &'static str> {
        args.next(); // 第 0 个是程序名，丢掉

        let Some(query) = args.next() else {
            return Err("Didn't get a query string");
        };
        let Some(file_path) = args.next() else {
            return Err("Didn't get a file path");
        };
        Ok(Config {
            query,
            file_path,
            ignore_case,
        })
    }

    /// 同一件事的另一种写法：用 `ok_or` + `?` 把 Option 转成 Result。
    fn build_v2b(mut args: impl Iterator<Item = String>) -> Result<Config, &'static str> {
        args.next();
        let query = args.next().ok_or("Didn't get a query string")?;
        let file_path = args.next().ok_or("Didn't get a file path")?;
        let ignore_case = env::var_os("C13_MINIGREP_IGNORE_CASE").is_some();
        Ok(Config {
            query,
            file_path,
            ignore_case,
        })
    }
}

/// 之前（官方 Listing 13-21）：可变的中间 Vec + for 循环。
fn search_v1<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    let mut results = Vec::new();
    for line in contents.lines() {
        if line.contains(query) {
            results.push(line);
        }
    }
    results
}

/// 之后（官方 Listing 13-22）：filter + collect，没有 `mut`。
fn search_v2<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    contents
        .lines()
        .filter(|line| line.contains(query))
        .collect()
}

/// 进一步（官方的“延伸练习”）：不 collect，直接返回迭代器；调用方决定怎么消费。
/// `+ 'a` 表示返回的迭代器借用了 `contents` 和 `query`（这里 query 是 move 进闭包的 &str 拷贝，
/// 不过为了让签名清晰，我们让 query 也标上 'a）。
fn search_v3_lazy<'a>(query: &'a str, contents: &'a str) -> impl Iterator<Item = &'a str> {
    contents.lines().filter(move |line| line.contains(query))
}

/// 大小写不敏感：先把 query 转小写；每一行也转小写后再比较（`to_lowercase` 会分配新 String）。
fn search_case_insensitive<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    let query = query.to_lowercase();
    contents
        .lines()
        .filter(|line| line.to_lowercase().contains(&query))
        .collect()
}

const POEM: &str = "\
Rust:
safe, fast, productive.
Pick three.
Duct tape.";

fn main() {
    println!("== 步骤 1: Config::build 去掉 clone ==");
    let args: Vec<String> = ["minigrep", "duct", "poem.txt"]
        .iter()
        .map(|s| s.to_string())
        .collect();

    let c1 = Config::build_v1(&args, false).unwrap();
    println!("  v1 (切片+clone): {c1:?}");

    // v2 拿走迭代器所有权。这里用 Vec 的 into_iter 模拟 env::args()；
    // 真实程序里就是 `Config::build(env::args())`。
    let c2 = Config::build_v2(args.clone().into_iter(), false).unwrap();
    println!("  v2 (迭代器)   : {c2:?}");
    println!("  两者相等: {}", c1 == c2);

    let c3 = Config::build_v2b(args.into_iter()).unwrap();
    println!("  v2b(ok_or + ?): {c3:?}");

    println!("  参数不够时:");
    println!(
        "    v1 -> {:?}",
        Config::build_v1(&["minigrep".to_string()], false)
    );
    println!(
        "    v2 -> {:?}",
        Config::build_v2(["minigrep".to_string()].into_iter(), false)
    );
    println!(
        "    v2 -> {:?}",
        Config::build_v2(["minigrep".to_string(), "q".to_string()].into_iter(), false)
    );
    println!(
        "  对比：v2 不必先 collect 成 Vec<String>，`Config::build(env::args())` 直接传迭代器。"
    );

    println!("\n== 步骤 2: search 的两种写法 ==");
    println!(
        "  文本:\n{}",
        POEM.lines()
            .map(|l| format!("    | {l}"))
            .collect::<Vec<_>>()
            .join("\n")
    );
    let r1 = search_v1("duct", POEM);
    let r2 = search_v2("duct", POEM);
    println!("  v1 for+push      : {r1:?}");
    println!("  v2 filter+collect: {r2:?}");
    println!("  相等: {}", r1 == r2);

    println!("\n== 步骤 3: 返回 impl Iterator（惰性）==");
    let lazy = search_v3_lazy("e", POEM).inspect(|l| println!("    惰性迭代器产出一行: {l:?}"));
    println!("  已经创建了迭代器，但还没有任何输出；现在只取第一个匹配：");
    let first = lazy.take(1).count();
    println!("  take(1) 之后迭代器产出了 {first} 行（其余行没有被检查，更没有分配结果 Vec）");

    println!("\n== 步骤 4: 大小写不敏感 ==");
    println!(
        "  search(\"rUsT\")             : {:?}",
        search_v2("rUsT", POEM)
    );
    println!(
        "  search_case_insensitive    : {:?}",
        search_case_insensitive("rUsT", POEM)
    );

    println!("\n== 步骤 5: 计数对比 ==");
    let mut calls_v1 = 0;
    let mut hits_v1 = Vec::new();
    for line in POEM.lines() {
        calls_v1 += 1;
        if line.contains("e") {
            hits_v1.push(line);
        }
    }
    let mut calls_v2 = 0;
    let hits_v2: Vec<_> = POEM
        .lines()
        .inspect(|_| calls_v2 += 1)
        .filter(|l| l.contains("e"))
        .collect();
    println!(
        "  v1 检查 {calls_v1} 行，命中 {}；v2 检查 {calls_v2} 行，命中 {}",
        hits_v1.len(),
        hits_v2.len()
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn build_v1_and_v2_agree() {
        let a = args(&["prog", "q", "f.txt"]);
        let c1 = Config::build_v1(&a, true).unwrap();
        let c2 = Config::build_v2(a.into_iter(), true).unwrap();
        assert_eq!(c1, c2);
        assert_eq!(c2.query, "q");
        assert_eq!(c2.file_path, "f.txt");
        assert!(c2.ignore_case);
    }

    #[test]
    fn build_reports_missing_arguments() {
        assert_eq!(
            Config::build_v1(&args(&["prog"]), false),
            Err("not enough arguments")
        );
        assert_eq!(
            Config::build_v2(args(&["prog"]).into_iter(), false),
            Err("Didn't get a query string")
        );
        assert_eq!(
            Config::build_v2(args(&["prog", "q"]).into_iter(), false),
            Err("Didn't get a file path")
        );
    }

    #[test]
    fn search_versions_agree() {
        for q in ["duct", "e", "zzz", "", "Rust"] {
            let v1 = search_v1(q, POEM);
            let v2 = search_v2(q, POEM);
            let v3: Vec<_> = search_v3_lazy(q, POEM).collect();
            assert_eq!(v1, v2, "query {q:?}");
            assert_eq!(v1, v3, "query {q:?}");
        }
    }

    #[test]
    fn one_result() {
        assert_eq!(vec!["safe, fast, productive."], search_v2("duct", POEM));
    }

    #[test]
    fn case_insensitive() {
        let contents = "Rust:\nsafe, fast, productive.\nPick three.\nTrust me.";
        assert_eq!(
            vec!["Rust:", "Trust me."],
            search_case_insensitive("rUsT", contents)
        );
    }
}
