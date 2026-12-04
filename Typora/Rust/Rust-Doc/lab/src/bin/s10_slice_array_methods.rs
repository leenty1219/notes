//! s10 切片 [T] 与数组 [T; N] 方法: 切分 / 分块 / 窗口 / 二分 / 旋转 / 填充 / 拷贝 / 数组专属
//!
//! 运行: `cargo run -p lab --bin s10_slice_array_methods`
//!
//! 观察输出:
//! - split_at / split_first / split_last / chunks / chunks_exact / rchunks / windows / chunk_by 对同一份数据的不同切法;
//! - binary_search 的 Ok/Err 含义, partition_point 在"有序且按谓词分区"的切片上做二分;
//! - rotate_left/right、fill、copy_from_slice、copy_within、swap_with_slice 这些"原地改"的方法;
//! - 数组专属: `map`、`std::array::from_fn`、`each_ref`、`try_from(&[T])`、`as_chunks`、`array_windows`、`first_chunk`、二维数组;
//! - 数组 `IntoIterator` 按值遍历(2021 起), 以及 `[T; N]` 与 `&[T]` 的转换。
//!
//! 试着改改:
//! 1. 把 `let arr: [i32; 3] = <[i32; 3]>::try_from(&data[..3]).unwrap();` 里的两个 `[i32; 3]` 都改成 `[i32; 4]`,
//!    运行时 panic: `called `Result::unwrap()` on an `Err` value: TryFromSliceError(())`。
//! 2. 把 `chunks_exact(4)` 改成 `chunks(0)`, 运行时 panic: `chunk size must be non-zero`。
//! 3. 把 `let zeros = [0u8; 4];` 改成 `let zeros: [u8; 5] = [0u8; 4];`,
//!    得到 `E0308`: mismatched types (expected an array with a size of 5, found one with a size of 4)。
//! 4. 把 `windows(3)` 改成 `windows(0)`, 运行时 panic: `window size must be non-zero`。
//! 5. 在 `section_copy` 里把 `dst.copy_from_slice(&src[..2])` 改成 `&src[..3]`(长度不同),
//!    运行时 panic: `copy_from_slice: source slice length (3) does not match destination slice length (2)`。

fn section_access() {
    println!("== 1. 取元素与切分 ==");
    let data = [10, 20, 30, 40, 50, 60, 70];
    println!(
        "first={:?} last={:?} get(9)={:?}",
        data.first(),
        data.last(),
        data.get(9)
    );
    println!("split_first = {:?}", data.split_first());
    println!("split_last  = {:?}", data.split_last());
    println!("split_at(3) = {:?}", data.split_at(3));
    println!("split_at_checked(9) = {:?}", data.split_at_checked(9));
    println!("first_chunk::<2> = {:?}", data.first_chunk::<2>());
    println!("last_chunk::<2>  = {:?}", data.last_chunk::<2>());
    println!(
        "split_first_chunk::<2> = {:?}",
        data.split_first_chunk::<2>()
    );
    let [a, .., z] = data; // 数组长度已知, 解构一定成功(对切片则需要 if let / match)
    println!("[a, .., z] 模式: {}", a + z);
    let arr: [i32; 3] = <[i32; 3]>::try_from(&data[..3]).unwrap(); // &[T] -> [T; N](复制; T: Copy)
    let arr_ref: &[i32; 3] = <&[i32; 3]>::try_from(&data[..3]).unwrap(); // &[T] -> &[T; N](零拷贝)
    println!(
        "try_from: {arr:?} {arr_ref:?} 长度不符 -> {:?}",
        <[i32; 3]>::try_from(&data[..2])
    );
    println!("slice::as_array::<3> = {:?}", data[..3].as_array::<3>());
    let (head, tail) = data.split_at(2);
    println!("head={head:?} tail={tail:?}");
    println!(
        "strip_prefix(&[10,20]) = {:?}",
        data.strip_prefix(&[10, 20])
    );
    println!(
        "starts_with={} ends_with={} contains(&40)={}",
        data.starts_with(&[10, 20]),
        data.ends_with(&[70]),
        data.contains(&40)
    );
    let mut m = [1, 2, 3, 4, 5];
    let (l, r) = m.split_at_mut(2);
    l[0] = r[0] * 100;
    println!("split_at_mut: {m:?}");
    if let Some((first, rest)) = m.split_first_mut() {
        *first = rest.iter().sum();
    }
    println!("split_first_mut: {m:?}");
}

fn section_chunk() {
    println!("\n== 2. 分块与窗口 ==");
    let d = [1, 2, 3, 4, 5, 6, 7];
    println!("chunks(3)       = {:?}", d.chunks(3).collect::<Vec<_>>());
    println!(
        "chunks_exact(3) = {:?} remainder={:?}",
        d.chunks_exact(3).collect::<Vec<_>>(),
        d.chunks_exact(3).remainder()
    );
    println!("rchunks(3)      = {:?}", d.rchunks(3).collect::<Vec<_>>());
    println!("windows(3)      = {:?}", d.windows(3).collect::<Vec<_>>());
    println!(
        "windows 求相邻差 = {:?}",
        d.windows(2).map(|w| w[1] - w[0]).collect::<Vec<_>>()
    );
    println!("windows 判升序  = {}", d.windows(2).all(|w| w[0] <= w[1]));
    let (chunks, rem) = d.as_chunks::<3>(); // 1.88+: 得到 &[[T; 3]] 与余数
    println!("as_chunks::<3>  = {chunks:?} rem={rem:?}");
    println!(
        "array_windows::<3> 首个 = {:?}",
        d.array_windows::<3>().next()
    ); // 1.94+
    let runs = [1, 1, 2, 3, 3, 3, 1];
    println!(
        "chunk_by(==)    = {:?}",
        runs.chunk_by(|a, b| a == b).collect::<Vec<_>>()
    );
    println!(
        "chunk_by(<=) 单调段 = {:?}",
        [1, 2, 2, 0, 5, 6, 1]
            .chunk_by(|a, b| a <= b)
            .collect::<Vec<_>>()
    );
    println!(
        "split(==0)      = {:?}",
        [1, 0, 2, 3, 0, 4].split(|x| *x == 0).collect::<Vec<_>>()
    );
    println!(
        "split_inclusive = {:?}",
        [1, 0, 2, 3, 0, 4]
            .split_inclusive(|x| *x == 0)
            .collect::<Vec<_>>()
    );
    println!(
        "splitn(2, ==0)  = {:?}",
        [1, 0, 2, 3, 0, 4]
            .splitn(2, |x| *x == 0)
            .collect::<Vec<_>>()
    );
    let words = [["a", "b"], ["c", "d"]];
    println!("concat={:?} join={:?}", words.concat(), words.join(&"-"));
    let strs = ["x", "y", "z"];
    println!(
        "[&str].concat()={} join(\",\")={}",
        strs.concat(),
        strs.join(",")
    );
    println!("flattened {:?}", [[1, 2], [3, 4]].as_flattened());
    println!("repeat(2) = {:?}", [1, 2].repeat(2));
}

fn section_search() {
    println!("\n== 3. 二分与定位 ==");
    let s = [1, 3, 5, 7, 9, 11];
    println!("binary_search(7)  = {:?}", s.binary_search(&7));
    println!(
        "binary_search(8)  = {:?} (Err 里是应插入位置)",
        s.binary_search(&8)
    );
    println!(
        "binary_search(0)  = {:?} / (99) = {:?}",
        s.binary_search(&0),
        s.binary_search(&99)
    );
    println!(
        "binary_search_by_key(&10, |x| x*2) = {:?}",
        s.binary_search_by_key(&10, |x| x * 2)
    );
    println!(
        "binary_search_by  = {:?}",
        s.binary_search_by(|p| p.cmp(&5))
    );
    println!(
        "partition_point(<6) = {} (第一个不满足谓词的位置)",
        s.partition_point(|&x| x < 6)
    );
    let mut sorted = vec![1, 3, 5];
    let pos = sorted.binary_search(&4).unwrap_or_else(|p| p);
    sorted.insert(pos, 4); // 有序插入
    println!("有序插入: {sorted:?}");
    let dup = [1, 2, 2, 2, 3];
    let lo = dup.partition_point(|&x| x < 2);
    let hi = dup.partition_point(|&x| x <= 2);
    println!("重复元素的范围 [{lo}, {hi}) = {:?}", &dup[lo..hi]);
    println!(
        "iter().position / any / all / find: {:?} {} {} {:?}",
        s.iter().position(|&x| x == 5),
        s.iter().any(|&x| x > 10),
        s.iter().all(|&x| x % 2 == 1),
        s.iter().find(|&&x| x > 4)
    );
    println!(
        "iter().max_by_key: {:?}",
        ["bb", "a", "ccc"].iter().max_by_key(|s| s.len())
    );
    let mut nth = [9, 1, 8, 2, 7, 3];
    let (_, median, _) = nth.select_nth_unstable(3);
    println!("select_nth_unstable(3) 第 4 小 = {median}");
}

fn section_mutate() {
    println!("\n== 4. 原地修改: swap / reverse / rotate / fill ==");
    let mut a = [1, 2, 3, 4, 5];
    a.swap(0, 4);
    println!("swap(0,4)     : {a:?}");
    a.reverse();
    println!("reverse       : {a:?}");
    a.rotate_left(2);
    println!("rotate_left(2): {a:?}");
    a.rotate_right(1);
    println!("rotate_right(1): {a:?}");
    a[1..4].reverse(); // 对子切片操作
    println!("a[1..4].reverse(): {a:?}");
    a.fill(0);
    println!("fill(0)       : {a:?}");
    let mut n = 0;
    a.fill_with(|| {
        n += 2;
        n
    });
    println!("fill_with     : {a:?}");
    a.iter_mut().for_each(|x| *x += 1);
    println!("iter_mut +1   : {a:?}");
    let mut s = [5, 4, 3, 2, 1];
    s.sort_unstable();
    println!("sort_unstable : {s:?}");
    s.sort_by_key(|&x| std::cmp::Reverse(x));
    println!("降序          : {s:?}");
    let mut fs = [2.5, -1.0, 7.0, 0.0];
    fs.sort_by(f64::total_cmp);
    println!("浮点 total_cmp: {fs:?}");
    let mx = fs.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    println!(
        "浮点最大值(fold(max)) = {mx}; max_by(total_cmp) = {:?}",
        fs.iter().copied().max_by(f64::total_cmp)
    );
    let mut pairs = [(2, 'b'), (1, 'z'), (2, 'a'), (1, 'y')];
    pairs.sort_by_key(|p| p.0);
    println!("稳定排序保序  : {pairs:?}");
}

fn section_copy() {
    println!("\n== 5. 拷贝: copy_from_slice / clone_from_slice / copy_within / swap_with_slice ==");
    let src = [1, 2, 3];
    let mut dst = [0; 5];
    dst[..2].copy_from_slice(&src[..2]); // 长度必须一致, 否则 panic; 只适用于 Copy
    println!("copy_from_slice: {dst:?}");
    let names = [String::from("a"), String::from("b")];
    let mut out = [String::new(), String::new()];
    out.clone_from_slice(&names); // 非 Copy 用 clone_from_slice
    println!("clone_from_slice: {out:?}");
    let mut w = [1, 2, 3, 4, 5, 6];
    w.copy_within(0..2, 4); // 同一切片内部拷贝, 区间可重叠
    println!("copy_within(0..2, 4): {w:?}");
    let mut x = [1, 2, 3];
    let mut y = [7, 8, 9];
    x.swap_with_slice(&mut y);
    println!("swap_with_slice: {x:?} {y:?}");
    let v = x.to_vec();
    let b: Box<[i32]> = x.into();
    println!("to_vec={v:?} Box<[T]>={b:?}");
    let owned: Vec<i32> = b.into_vec();
    println!("into_vec={owned:?}");
    let mut vv = vec![1, 2, 3, 4];
    let [a, b] = vv.get_disjoint_mut([0, 3]).unwrap(); // 下标越界或重叠时返回 Err
    std::mem::swap(a, b);
    println!("get_disjoint_mut 交换首尾: {vv:?}");
}

fn section_array() {
    println!("\n== 6. 数组专属 ==");
    let zeros = [0u8; 4];
    let squares: [u32; 5] = std::array::from_fn(|i| (i * i) as u32); // 由下标生成
    println!("{zeros:?} {squares:?} len={}", squares.len());
    println!("map: {:?}", [1, 2, 3].map(|x| x * 10)); // 编译期定长, 返回新数组
    println!("map 改类型: {:?}", ["1", "22"].map(str::len));
    let strs = [String::from("a"), String::from("bb")];
    let lens = strs.each_ref().map(|s| s.len()); // [String; N] -> [&String; N], 不移动
    println!("each_ref().map: {lens:?} 原数组仍可用: {strs:?}");
    let mut nums = [1, 2, 3];
    for r in nums.each_mut() {
        *r += 1;
    }
    println!("each_mut: {nums:?}");
    for x in [String::from("p"), String::from("q")] {
        print!("按值遍历 {x} "); // 2021 起 [T; N]::into_iter 按值
    }
    println!();
    for x in &[1, 2] {
        print!("&{x} ");
    }
    println!();
    let a = [1, 2, 3];
    let b = [1, 2, 4];
    println!(
        "a == b: {}, a < b: {} (字典序; 只有长度相同的数组才可比较)",
        a == b,
        a < b
    );
    println!(
        "vec == a: {} a == slice: {} (反过来 `a == vec` 不能编译)",
        vec![1, 2, 3] == a,
        a == [1, 2, 3][..]
    );
    let slice: &[i32] = &a; // 数组 -> 切片(unsized coercion)
    let slice2 = a.as_slice();
    println!("{slice:?} {slice2:?} {}", slice.len());
    let grid = [[0u8; 3]; 2]; // 2 行 3 列: 外层是行
    println!(
        "grid.len()={} grid[0].len()={} {grid:?}",
        grid.len(),
        grid[0].len()
    );
    let mut g = [[0; 3]; 3];
    for (i, row) in g.iter_mut().enumerate() {
        for (j, cell) in row.iter_mut().enumerate() {
            *cell = i * 3 + j;
        }
    }
    println!("{g:?}");
    let transposed: [[usize; 3]; 3] = std::array::from_fn(|j| std::array::from_fn(|i| g[i][j]));
    println!("转置: {transposed:?}");
    let flat: Vec<usize> = g.iter().flatten().copied().collect();
    println!("flatten: {flat:?}");
    println!("[T; 0]: {:?} (零长度数组合法)", <[i32; 0]>::default());
    let default_arr: [String; 3] = Default::default();
    println!("Default: {default_arr:?}");
    let it = [1, 2, 3].into_iter();
    println!("array::IntoIter 长度已知: {}", it.len());
    let [x, y, z] = [1, 2, 3]; // 解构
    println!("解构 {x} {y} {z}");
    const N: usize = 4;
    let c = [7u8; N]; // 长度须为常量
    println!("const 长度 {c:?}");
}

fn main() {
    section_access();
    section_chunk();
    section_search();
    section_mutate();
    section_copy();
    section_array();
}
