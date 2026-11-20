//! # e11_proptest：属性测试（property-based testing）入门
//!
//! 属性测试不写“输入 X 得到输出 Y”，而是写“对**任意**输入，某个性质都成立”，
//! 由框架随机生成几百组输入；一旦失败，还会自动把输入**缩小**（shrink）到最小反例。
//!
//! ```text
//! cargo run  -p lab-ext --bin e11_proptest
//! cargo test -p lab-ext --bin e11_proptest
//! cargo test -p lab-ext --bin e11_proptest -- --ignored        # 看一次“故意有 bug”的 shrink 输出
//! PROPTEST_CASES=2000 cargo test -p lab-ext --bin e11_proptest # 提高每个性质的随机用例数
//! ```
//!
//! 注意：`proptest` 在 `lab-ext/Cargo.toml` 里是 `[dev-dependencies]`，所以只有 `cargo test`
//! 才能用它；`cargo run` 编译的正式程序里看不到它（这也是 dev-dependency 的定义）。
//!
//! ## 观察什么
//! - `main` 只演示被测函数，真正的内容在 `#[cfg(test)] mod tests` 里。
//! - `--ignored` 的那个测试有 bug：框架会找到反例，并把它缩小成最简单的形式（例如 `[1, 0]` 之类），
//!   正常的库项目里框架还会把失败用例写进 `proptest-regressions/*.txt`，下次优先重放；
//!   这里是 bin 目标，proptest 找不到 lib.rs/main.rs，所以用 `failure_persistence: None` 关掉了落盘。
//!
//! ## 试着改改
//! 1. 把 `dedup_sorted` 里的 `v.dedup()` 删掉，跑 `cargo test`，观察 `no_adjacent_duplicates` 失败及缩小结果。
//! 2. 把 `proptest!` 里 `0..100i32` 的范围改成 `any::<i32>()`，看 `clamp_to_range` 在边界值上是否仍然成立。
//! 3. 用 `PROPTEST_CASES=5` 和 `PROPTEST_CASES=5000` 各跑一次，比较耗时。
//! 4. 把 `reverse_twice_is_identity` 里的 `prop_assert_eq!` 换成普通的 `assert_eq!`：也能工作，
//!    但失败时不会走 proptest 的“优雅失败 + 缩小”路径里的 `TestCaseError`（结果仍会缩小）。

/// 排序并去重。性质：结果有序、无相邻重复、元素集合不变。
fn dedup_sorted(mut v: Vec<i32>) -> Vec<i32> {
    v.sort();
    v.dedup();
    v
}

/// 把 x 限制到 [lo, hi]
fn clamp_to_range(x: i32, lo: i32, hi: i32) -> i32 {
    x.max(lo).min(hi)
}

/// 简单的“游程编码”：aaabcc -> [(a,3),(b,1),(c,2)]
fn rle_encode(s: &str) -> Vec<(char, usize)> {
    let mut out: Vec<(char, usize)> = Vec::new();
    for c in s.chars() {
        match out.last_mut() {
            Some((last, n)) if *last == c => *n += 1,
            _ => out.push((c, 1)),
        }
    }
    out
}

fn rle_decode(pairs: &[(char, usize)]) -> String {
    pairs
        .iter()
        .flat_map(|&(c, n)| std::iter::repeat_n(c, n))
        .collect()
}

fn main() {
    println!("== 1. dedup_sorted ==");
    println!("{:?}", dedup_sorted(vec![3, 1, 3, 2, 1]));

    println!("\n== 2. clamp_to_range ==");
    println!("{}", clamp_to_range(150, 0, 100));

    println!("\n== 3. 游程编码 ==");
    let enc = rle_encode("aaabcc");
    println!("{enc:?} -> {:?}", rle_decode(&enc));

    println!("\n请运行: cargo test -p lab-ext --bin e11_proptest");
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    // bin 目标里不落盘失败用例（见文件头说明）；库项目里直接用默认配置即可
    fn no_persist() -> ProptestConfig {
        ProptestConfig {
            failure_persistence: None,
            ..ProptestConfig::default()
        }
    }

    // 先写一个普通的例子测试，对比属性测试的区别
    #[test]
    fn example_based() {
        assert_eq!(dedup_sorted(vec![3, 1, 3, 2, 1]), vec![1, 2, 3]);
    }

    proptest! {
        #![proptest_config(no_persist())]

        // 性质 1：反转两次等于原样（任意 Vec<i32>）
        #[test]
        fn reverse_twice_is_identity(v in proptest::collection::vec(any::<i32>(), 0..50)) {
            let mut w = v.clone();
            w.reverse();
            w.reverse();
            prop_assert_eq!(v, w);
        }

        // 性质 2：dedup_sorted 的结果是严格递增的，且每个元素都来自输入
        #[test]
        fn no_adjacent_duplicates(v in proptest::collection::vec(any::<i32>(), 0..50)) {
            let out = dedup_sorted(v.clone());
            prop_assert!(out.windows(2).all(|w| w[0] < w[1]));
            prop_assert!(out.iter().all(|x| v.contains(x)));
        }

        // 性质 3：幂等（再做一次不变）
        #[test]
        fn dedup_is_idempotent(v in proptest::collection::vec(any::<i32>(), 0..50)) {
            let once = dedup_sorted(v);
            let twice = dedup_sorted(once.clone());
            prop_assert_eq!(once, twice);
        }

        // 性质 4：clamp 的结果总在范围内；输入为 lo..hi 之内时保持不变
        #[test]
        fn clamp_to_range_stays_in_range(x in any::<i32>(), a in 0..100i32, b in 0..100i32) {
            let (lo, hi) = if a <= b { (a, b) } else { (b, a) };
            let y = clamp_to_range(x, lo, hi);
            prop_assert!(lo <= y && y <= hi);
            if lo <= x && x <= hi {
                prop_assert_eq!(x, y);
            }
        }

        // 性质 5：往返（roundtrip）——属性测试里最常用的一类。
        // 用正则字符串策略生成只含 a-c 的短字符串
        #[test]
        fn rle_roundtrip(s in "[a-c]{0,30}") {
            prop_assert_eq!(rle_decode(&rle_encode(&s)), s);
        }
    }

    // 故意有 bug：声称“所有数相加不会溢出”，proptest 会找到反例并缩小
    #[test]
    #[ignore = "故意失败，用 -- --ignored 观察 shrink 的输出"]
    fn buggy_property_for_shrink_demo() {
        proptest!(no_persist(), |(a in any::<u8>(), b in any::<u8>())| {
            prop_assert!(a.checked_add(b).is_some(), "a={a}, b={b} 溢出");
        });
    }
}
