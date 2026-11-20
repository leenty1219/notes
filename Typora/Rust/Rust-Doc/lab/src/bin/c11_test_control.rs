//! # c11_test_control：控制测试怎么跑——并行/串行、输出、过滤、忽略
//!
//! 这个文件里的测试专门为了“被命令行选项摆弄”而设计，被测代码本身很简单。
//!
//! ```text
//! cargo run  -p lab --bin c11_test_control
//! cargo test -p lab --bin c11_test_control                          # 默认：并行
//! cargo test -p lab --bin c11_test_control -- --test-threads=1      # 串行，按字母顺序
//! cargo test -p lab --bin c11_test_control -- --nocapture --test-threads=1
//! cargo test -p lab --bin c11_test_control -- --list                # 只列出
//! cargo test -p lab --bin c11_test_control math                     # 名字含 math 的
//! cargo test -p lab --bin c11_test_control tests::math::add_small -- --exact  # 精确匹配单个（要写完整路径）
//! cargo test -p lab --bin c11_test_control -- --skip slow           # 跳过名字含 slow 的
//! cargo test -p lab --bin c11_test_control -- --ignored             # 只跑 #[ignore]
//! cargo test -p lab --bin c11_test_control -- --include-ignored     # 全跑
//! cargo test -p lab --bin c11_test_control -- --show-output         # 通过的测试也显示输出
//! cargo test -p lab --bin c11_test_control --no-run                 # 只编译，不运行
//! ```
//!
//! ## 观察什么
//! - 并行时 4 个 `slow_*` 测试总耗时≈ 一个的耗时；`--test-threads=1` 时≈ 四个之和。
//! - 默认通过的测试其 `println!` 不显示；`--nocapture` 或 `--show-output` 才显示。
//! - 过滤是“子串匹配”：`math` 会同时匹配 `math::add_small` 和 `math::mul_small`。
//! - `--` 之前的参数给 cargo，之后的给测试二进制（libtest）。
//!
//! ## 试着改改
//! 1. 分别用默认和 `--test-threads=1` 跑，对比 `finished in ...s`。
//! 2. 把某个 `math::` 测试改成 `assert_eq!(1, 2)`，再用 `cargo test ... math` 与 `... text` 观察过滤。
//! 3. 给 `text::shout` 测试加 `#[ignore]`，看汇总里的 `1 ignored`；再用 `--ignored` 跑它。
//! 4. 运行 `cargo test -p lab --bin c11_test_control -- --help`，找到本表之外的选项
//!    （如 `--format`、`--shuffle`；有些选项在稳定版需要 `-Z unstable-options`）。

fn add(a: i32, b: i32) -> i32 {
    a + b
}

fn mul(a: i32, b: i32) -> i32 {
    a * b
}

fn shout(s: &str) -> String {
    s.to_uppercase() + "!"
}

fn main() {
    println!("== 被测函数 ==");
    println!("add(2, 3) = {}", add(2, 3));
    println!("mul(2, 3) = {}", mul(2, 3));
    println!("shout(\"hi\") = {}", shout("hi"));
    println!(
        "\n请用 `cargo test -p lab --bin c11_test_control -- ...` 的各种选项运行测试，见文件头注释"
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread;
    use std::time::Duration;

    // 测试可以嵌套模块，名字就变成 tests::math::add_small，过滤时可以只写 math
    mod math {
        use super::*;

        #[test]
        fn add_small() {
            println!("[{:?}] add_small 开始", thread::current().name());
            assert_eq!(add(2, 3), 5);
        }

        #[test]
        fn mul_small() {
            assert_eq!(mul(2, 3), 6);
        }
    }

    mod text {
        use super::*;

        #[test]
        fn shout_adds_bang() {
            assert_eq!(shout("hi"), "HI!");
        }
    }

    // 4 个各睡 300ms 的测试：并行 ≈ 0.3s，串行 ≈ 1.2s
    macro_rules! slow {
        ($($name:ident),*) => {$(
            #[test]
            fn $name() {
                println!("[{:?}] {} 开始", thread::current().name(), stringify!($name));
                thread::sleep(Duration::from_millis(300));
                println!("[{:?}] {} 结束", thread::current().name(), stringify!($name));
            }
        )*};
    }

    slow!(slow_a, slow_b, slow_c, slow_d);

    #[test]
    #[ignore = "需要手动开启：--ignored"]
    fn needs_special_environment() {
        println!("被 --ignored 或 --include-ignored 选中时才会执行");
    }
}
