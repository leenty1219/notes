//! # c13_iterator_adaptors_tour：迭代器适配器（adapter）大巡礼
//!
//! 运行：`cargo run -p lab --bin c13_iterator_adaptors_tour`
//!
//! 适配器 = 吃进一个迭代器、吐出另一个迭代器，本身惰性，不干活。每个例子的输出都带上了
//! “输入 -> 输出”，方便你对照代码逐行验证。配套文档 docs/ch13-closures-iterators.md 里有总表。
//!
//! 观察：
//! - 步骤 1：变换类：map / filter / filter_map / flat_map / flatten
//! - 步骤 2：截取类：take / skip / take_while / skip_while / map_while / step_by
//! - 步骤 3：组合类：chain / zip / unzip / enumerate / rev
//! - 步骤 4：有状态类：peekable / scan / fuse / inspect / cycle
//! - 步骤 5：切片专用：windows / chunks / chunks_exact / rchunks / chunk_by / split
//! - 步骤 6：借用变拥有：cloned / copied；以及 by_ref
//! - 步骤 7：几个容易踩的顺序坑：`rev().enumerate()` vs `enumerate().rev()`，`take_while` 会吃掉一个元素
//!
//! ## 试着改改
//! 1. 步骤 3：把 `zip` 的两个长度改得不一样，观察结果长度（以较短者为准）。
//! 2. 步骤 3：把 `"héllo"` 换成 `"🇨🇳"`（两个码点），`chars().rev()` 之后变成另一个国家的旗（字符 ≠ 字素簇）。
//! 3. 步骤 6：把 `.copied()` 换成 `.cloned()` 对 `Vec<String>` 迭代，会成功；对 `.copied()` 会 E0277（`String` 不是 `Copy`）。
//! 4. 步骤 4：把 `cycle()` 后面的 `.take(7)` 删掉，程序会无限循环（Ctrl-C 终止）。
//! 5. 步骤 1：给 `flatten` 一个 `Vec<i32>` 的迭代器（元素不是可迭代的）：E0277。

fn main() {
    step1_transform();
    step2_limit();
    step3_combine();
    step4_stateful();
    step5_slices();
    step6_cloned_copied_by_ref();
    step7_order_pitfalls();
}

// ---------------------------------------------------------------------------
// 步骤 1：变换类
// ---------------------------------------------------------------------------

fn step1_transform() {
    println!("== 步骤 1: 变换类 ==");

    // map：一进一出，逐个变换
    let v: Vec<i32> = [1, 2, 3].iter().map(|x| x * 10).collect();
    println!("  map(x*10)            [1,2,3] -> {v:?}");

    // filter：保留闭包返回 true 的元素。注意闭包参数是 &Item：iter() 的 Item 是 &i32，所以是 &&i32。
    let v: Vec<i32> = (1..=10).filter(|n| n % 3 == 0).collect();
    println!("  filter(n%3==0)       1..=10 -> {v:?}");

    // filter_map：map + filter 合体，闭包返回 Option，None 被丢掉、Some(x) 取出 x
    let v: Vec<i32> = ["1", "x", "3", "-4", ""]
        .iter()
        .filter_map(|s| s.parse().ok())
        .collect();
    println!("  filter_map(parse.ok) [\"1\",\"x\",\"3\",\"-4\",\"\"] -> {v:?}");

    // flat_map：map 返回一个可迭代物，然后拍平（= map + flatten）
    let v: Vec<char> = ["ab", "cd"].iter().flat_map(|s| s.chars()).collect();
    println!("  flat_map(chars)      [\"ab\",\"cd\"] -> {v:?}");

    // flatten：把“可迭代物的迭代器”拍平一层；Option 也是可迭代的（Some=1个，None=0个）
    let nested = vec![vec![1, 2], vec![], vec![3]];
    let v: Vec<i32> = nested.into_iter().flatten().collect();
    println!("  flatten              [[1,2],[],[3]] -> {v:?}");
    let opts = [Some(1), None, Some(3)];
    let v: Vec<i32> = opts.into_iter().flatten().collect();
    println!("  flatten(Option)      [Some(1),None,Some(3)] -> {v:?}");
    // Result 也是可迭代的：Ok(x) 产出一个，Err 产出零个，所以 flatten 能“丢掉所有错误”
    let rs: [Result<i32, String>; 3] = [Ok(1), Err("坏".into()), Ok(3)];
    let v: Vec<i32> = rs.into_iter().flatten().collect();
    println!("  flatten(Result)      [Ok(1),Err,Ok(3)] -> {v:?}（错误被静默丢弃，慎用）");
}

// ---------------------------------------------------------------------------
// 步骤 2：截取类
// ---------------------------------------------------------------------------

fn step2_limit() {
    println!("\n== 步骤 2: 截取类 ==");
    let v: Vec<_> = (1..=10).take(3).collect();
    println!("  take(3)              1..=10 -> {v:?}");
    let v: Vec<_> = (1..=10).skip(7).collect();
    println!("  skip(7)              1..=10 -> {v:?}");
    let v: Vec<_> = [1, 2, 3, 10, 1, 2].iter().take_while(|&&x| x < 5).collect();
    println!(
        "  take_while(<5)       [1,2,3,10,1,2] -> {v:?}（遇到第一个不满足就停，后面的 1,2 不再看）"
    );
    let v: Vec<_> = [1, 2, 3, 10, 1, 2].iter().skip_while(|&&x| x < 5).collect();
    println!("  skip_while(<5)       [1,2,3,10,1,2] -> {v:?}（一旦开始产出就不再检查）");

    // map_while：map + take_while。闭包返回 None 就停止。常用于“解析到第一个失败为止”
    let v: Vec<i32> = ["1", "2", "x", "4"]
        .iter()
        .map_while(|s| s.parse().ok())
        .collect();
    println!(
        "  map_while(parse.ok)  [\"1\",\"2\",\"x\",\"4\"] -> {v:?}（对比 filter_map 会得到 [1,2,4]）"
    );

    let v: Vec<_> = (0..20).step_by(5).collect();
    println!("  step_by(5)           0..20 -> {v:?}（第一个一定产出，然后每隔 n-1 个取一个）");
    let v: Vec<_> = (0..=10).rev().step_by(3).collect();
    println!("  rev().step_by(3)     0..=10 -> {v:?}");
}

// ---------------------------------------------------------------------------
// 步骤 3：组合类
// ---------------------------------------------------------------------------

fn step3_combine() {
    println!("\n== 步骤 3: 组合类 ==");
    let v: Vec<_> = [1, 2].iter().chain([3, 4].iter()).collect();
    println!("  chain                [1,2]+[3,4] -> {v:?}");
    // chain 的参数是 IntoIterator，所以可以直接传数组/Vec/Option
    let v: Vec<_> = (1..3).chain([10, 20]).chain(Some(99)).collect();
    println!("  chain(IntoIterator)  1..3 + [10,20] + Some(99) -> {v:?}");

    let names = ["a", "b", "c"];
    let ages = [30, 25];
    let v: Vec<_> = names.iter().zip(ages.iter()).collect();
    println!("  zip                  3 个名字 zip 2 个年龄 -> {v:?}（以短者为准）");

    // unzip：zip 的逆运算，把 (A,B) 的迭代器拆成两个集合
    let (xs, ys): (Vec<i32>, Vec<char>) = [(1, 'a'), (2, 'b'), (3, 'c')].into_iter().unzip();
    println!("  unzip                -> {xs:?} 和 {ys:?}");

    let v: Vec<_> = ["x", "y", "z"].iter().enumerate().collect();
    println!("  enumerate            -> {v:?}");
    let v: Vec<_> = ["x", "y", "z"].iter().zip(1..).collect();
    println!("  zip(1..) 从 1 开始编号 -> {v:?}");

    let v: Vec<_> = (1..=4).rev().collect();
    println!("  rev                  1..=4 -> {v:?}（需要 DoubleEndedIterator）");

    // rev 只对“双端迭代器”可用。chars() 是双端的，但是它按 Unicode 码点（char）反转，不是按“用户看到的字”。
    let s = "héllo";
    let r: String = s.chars().rev().collect();
    println!("  chars().rev()        {s:?} -> {r:?}");
    // 组合字符（e + 重音符 U+0301）会被拆开：反转后重音符跑到了前一个字符上
    let combining = "e\u{301}x"; // 显示为 éx
    let r: String = combining.chars().rev().collect();
    println!(
        "  组合字符反转         {combining:?}（{} 个 char）-> {r:?}（重音符落在了 x 上）",
        combining.chars().count()
    );
    println!("  想按字素簇（grapheme）反转要用第三方 crate unicode-segmentation");
}

// ---------------------------------------------------------------------------
// 步骤 4：有状态类
// ---------------------------------------------------------------------------

fn step4_stateful() {
    println!("\n== 步骤 4: 有状态类 ==");

    // peekable：偷看下一个元素而不消费。写词法分析器 / 合并连续元素时必备。
    let mut it = "123+45".chars().peekable();
    let mut tokens: Vec<String> = Vec::new();
    while let Some(&c) = it.peek() {
        if c.is_ascii_digit() {
            let mut num = String::new();
            while let Some(&d) = it.peek() {
                if d.is_ascii_digit() {
                    num.push(d);
                    it.next(); // 真正消费
                } else {
                    break;
                }
            }
            tokens.push(num);
        } else {
            tokens.push(c.to_string());
            it.next();
        }
    }
    println!("  peekable 做分词       \"123+45\" -> {tokens:?}");

    // next_if / next_if_eq：peek + 条件满足才消费，比上面手写更简洁
    let mut it = [1, 2, 3, 10, 11].into_iter().peekable();
    let mut small = vec![];
    while let Some(x) = it.next_if(|&x| x < 5) {
        small.push(x);
    }
    println!(
        "  next_if(<5)          取到 {small:?}，剩下首元素 {:?}",
        it.peek()
    );

    // scan：带状态的 map（类似 fold 但每步都产出）。闭包第一个参数是 &mut 状态，返回 Option，None 则终止。
    let v: Vec<i32> = [1, 2, 3, 4]
        .iter()
        .scan(0, |acc, &x| {
            *acc += x;
            Some(*acc)
        })
        .collect();
    println!("  scan（前缀和）        [1,2,3,4] -> {v:?}");

    // fuse：保证第一次 None 之后永远 None。有些自定义迭代器耗尽后可能“复活”。
    struct Flaky(u8);
    impl Iterator for Flaky {
        type Item = u8;
        fn next(&mut self) -> Option<u8> {
            self.0 += 1;
            // 奇数次返回 None，偶数次返回 Some：故意违反“耗尽后一直 None”的惯例
            if self.0 % 2 == 1 { None } else { Some(self.0) }
        }
    }
    let raw: Vec<_> = {
        let mut f = Flaky(0);
        (0..4).map(|_| f.next()).collect()
    };
    let fused: Vec<_> = {
        let mut f = Flaky(0).fuse();
        (0..4).map(|_| f.next()).collect()
    };
    println!("  fuse                 裸调用 {raw:?} / fuse 之后 {fused:?}");

    // inspect：偷看每个元素（调试用），不改变流。
    let sum: i32 = [1, 2, 3]
        .iter()
        .inspect(|x| println!("    inspect 看到 {x}"))
        .map(|x| x * 2)
        .inspect(|x| println!("    map 之后变成 {x}"))
        .sum();
    println!("  inspect 链末尾 sum = {sum}");

    // cycle：无限重复一个（可克隆的）迭代器，必须配合 take 之类
    let v: Vec<_> = ["红", "绿", "蓝"].iter().cycle().take(7).collect();
    println!("  cycle().take(7)      -> {v:?}");
}

// ---------------------------------------------------------------------------
// 步骤 5：切片专用
// ---------------------------------------------------------------------------

fn step5_slices() {
    println!("\n== 步骤 5: 切片方法（返回迭代器，但不是 Iterator 的方法）==");
    let data = [1, 2, 3, 4, 5];

    let v: Vec<_> = data.windows(3).collect();
    println!("  windows(3)           {data:?} -> {v:?}（重叠滑窗，共 len-n+1 个）");
    let v: Vec<_> = data.chunks(2).collect();
    println!("  chunks(2)            -> {v:?}（不重叠，最后一块可能更短）");
    let v: Vec<_> = data.chunks_exact(2).collect();
    println!(
        "  chunks_exact(2)      -> {v:?}，余数 {:?}（只给整块，余数另取）",
        data.chunks_exact(2).remainder()
    );
    let v: Vec<_> = data.rchunks(2).collect();
    println!("  rchunks(2)           -> {v:?}（从尾部开始分块）");

    // chunk_by：按相邻元素的关系分组（1.77 稳定；旧名字 group_by 是 itertools 里的）
    let runs = [1, 1, 2, 3, 3, 3, 1];
    let v: Vec<_> = runs.chunk_by(|a, b| a == b).collect();
    println!("  chunk_by(==)         {runs:?} -> {v:?}");
    let ups = [1, 2, 3, 2, 3, 4, 1];
    let v: Vec<_> = ups.chunk_by(|a, b| a <= b).collect();
    println!("  chunk_by(<=)         {ups:?} -> {v:?}（连续不下降的“上升段”）");

    // split：按分隔元素拆
    let v: Vec<_> = [1, 0, 2, 3, 0, 4].split(|&x| x == 0).collect();
    println!("  split(==0)           -> {v:?}");

    // 字符串上也有一组：
    let line = "a,b,,c";
    println!(
        "  str::split(',')      {:?}",
        line.split(',').collect::<Vec<_>>()
    );
    println!(
        "  str::split_whitespace {:?}",
        " 多  个 空白 ".split_whitespace().collect::<Vec<_>>()
    );
    println!(
        "  str::lines           {:?}",
        "第一行\n第二行\r\n第三行".lines().collect::<Vec<_>>()
    );
}

// ---------------------------------------------------------------------------
// 步骤 6：cloned / copied / by_ref
// ---------------------------------------------------------------------------

// 这里就是要演示 copied/cloned 本身；clippy 会建议在切片上直接 to_vec()。
#[allow(clippy::iter_cloned_collect)]
fn step6_cloned_copied_by_ref() {
    println!("\n== 步骤 6: cloned / copied / by_ref ==");

    // copied：&T -> T，要求 T: Copy（廉价、明确）
    let nums = [1, 2, 3];
    let v: Vec<i32> = nums.iter().copied().collect();
    println!("  copied               &i32 -> i32: {v:?}");
    // cloned：&T -> T，要求 T: Clone（可能很贵，比如 String）
    let strs = [String::from("a"), String::from("b")];
    let v: Vec<String> = strs.iter().cloned().collect();
    println!("  cloned               &String -> String: {v:?}（每个元素都 clone 了一份，有分配）");

    // by_ref：借用迭代器本身，做完之后原迭代器还能接着用（因为 &mut I 也是迭代器）
    let mut it = 1..=10; // Range 本身就是迭代器，不需要 .into_iter()
    let first_three: Vec<_> = it.by_ref().take(3).collect();
    let next_two: Vec<_> = it.by_ref().take(2).collect();
    let rest: Vec<_> = it.collect();
    println!("  by_ref               前三 {first_three:?}，再两个 {next_two:?}，其余 {rest:?}");
    // 如果不用 by_ref，`it.take(3)` 会拿走 it 的所有权，之后 it 不能再用。
}

// ---------------------------------------------------------------------------
// 步骤 7：顺序坑
// ---------------------------------------------------------------------------

fn step7_order_pitfalls() {
    println!("\n== 步骤 7: 顺序决定结果 ==");
    let s = ["a", "b", "c"];

    // 先 rev 再 enumerate：编号从 0 开始，元素倒着来
    let a: Vec<_> = s.iter().rev().enumerate().collect();
    // 先 enumerate 再 rev：保留原始下标，只是倒着输出
    let b: Vec<_> = s.iter().enumerate().rev().collect();
    println!("  rev().enumerate()    -> {a:?}（新编号）");
    println!("  enumerate().rev()    -> {b:?}（原下标；要求 ExactSizeIterator + DoubleEnded）");

    // take_while 会“吃掉”第一个不满足条件的元素（它必须取出来才能判断）
    let mut it = [1, 2, 3, 4, 5].into_iter();
    let head: Vec<_> = it.by_ref().take_while(|&x| x < 3).collect();
    let rest: Vec<_> = it.collect();
    println!(
        "  take_while+by_ref    head {head:?}，rest {rest:?}（3 被吃掉了！想保留请用 peekable + next_if）"
    );

    // skip 和 take 的先后：先 skip 再 take 与先 take 再 skip 不同
    let a: Vec<_> = (0..10).skip(2).take(3).collect();
    let b: Vec<_> = (0..10).take(3).skip(2).collect();
    println!("  skip(2).take(3)      -> {a:?}；take(3).skip(2) -> {b:?}");

    // filter 再 map vs map 再 filter：闭包参数类型也不同
    let a: Vec<_> = (1..=6).filter(|x| x % 2 == 0).map(|x| x * x).collect();
    let b: Vec<_> = (1..=6).map(|x| x * x).filter(|x| x % 2 == 0).collect();
    println!(
        "  filter→map {a:?}  /  map→filter {b:?}（结果相同但工作量不同：先 filter 先减少数据）"
    );
}
