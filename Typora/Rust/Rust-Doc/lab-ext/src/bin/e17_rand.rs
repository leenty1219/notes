//! # e17 · rand 0.9：新 API 命名、可复现的随机数、分布、洗牌与抽样
//!
//! 运行：`cargo run -p lab-ext --bin e17_rand`
//!
//! 观察什么：
//! - rand 0.9 把一批方法改了名，网上大量旧教程还是 0.8 的写法（见第 1 步对照表）；
//! - 想要“每次运行都一样”的结果，用带种子的 `StdRng::seed_from_u64`（测试、模拟、游戏回放常用）；
//!   默认 `rand::rng()` 是每线程自动播种的密码学安全生成器，不能手动指定种子；
//! - 数值范围用 `random_range(1..=6)`（含右端）/ `random_range(0.0..1.0)`；
//! - 切片的随机方法在 trait `IndexedRandom`（`choose`）与 `SliceRandom`（`shuffle`）里，要 `use`；
//! - 加权抽样用 `rand::distr::weighted::WeightedIndex`；
//! - 为了输出稳定，所有“看得见的数字”都来自固定种子下的**性质**（范围、相等性），而不是具体数值：
//!   **rand 不保证不同版本之间，同一个种子产生同样的数字**（`StdRng` 的算法允许变化；要跨版本稳定请直接用
//!   `rand_chacha::ChaCha8Rng` 等具体算法）。
//!
//! 试着改改：
//! 1. 把 `seed_from_u64(42)` 的种子改成别的数，观察第 3 步打印的“相等”仍是 true，但具体序列变了
//!    （把 `println!("{:?}", a)` 加上去自己看）；
//! 2. 把 `random_range(1..=6)` 改成 `random_range(6..=1)`，观察 panic（`cannot sample empty range`）；
//! 3. 删掉 `use rand::seq::SliceRandom;`，观察 E0599（no method named `shuffle`）；
//! 4. 把 `WeightedIndex::new([0, 0])` 的权重全改 0，观察 `Err(InsufficientNonZero)`。

use rand::distr::weighted::WeightedIndex;
use rand::distr::{Alphanumeric, Distribution, Uniform};
use rand::rngs::StdRng;
use rand::seq::{IndexedRandom, SliceRandom};
use rand::{Rng, SeedableRng};

fn step(title: &str) {
    println!("\n── {title} ──");
}

fn main() {
    step("1. 0.8 → 0.9 改名对照（只是文字提示，下面都用新名）");
    let table = [
        ("rand::thread_rng()", "rand::rng()"),
        (
            "rng.gen::<T>()",
            "rng.random::<T>()   ← `gen` 在 edition 2024 是保留字！",
        ),
        ("rng.gen_range(a..b)", "rng.random_range(a..b)"),
        ("rng.gen_bool(p)", "rng.random_bool(p)"),
        ("rng.gen_ratio(n, d)", "rng.random_ratio(n, d)"),
        ("rand::random::<T>()", "rand::random::<T>()   （不变）"),
        ("rng.sample_iter(..)", "rng.sample_iter(..)   （不变）"),
        ("rand::distributions::*", "rand::distr::*"),
        ("Standard", "StandardUniform"),
        (
            "slice.choose(&mut rng)",
            "slice.choose(&mut rng)   （需 use IndexedRandom）",
        ),
        (
            "seq::SliceRandom::choose",
            "choose 移到 IndexedRandom；shuffle 仍在 SliceRandom",
        ),
        ("StdRng::from_entropy()", "StdRng::from_os_rng()"),
        (
            "OsRng 在 rand::rngs",
            "rand::rngs::OsRng 需要特性 os_rng（默认已开）",
        ),
    ];
    for (old, new) in table {
        println!("  {old:<28} →  {new}");
    }

    step("2. 最常用的几个入口（每次运行结果不同，所以只打印性质）");
    let mut rng = rand::rng(); // 线程本地、自动播种、密码学安全（ChaCha12）
    let dice: u8 = rng.random_range(1..=6); // 含两端
    let unit: f64 = rng.random(); // 对浮点是 [0, 1)
    let coin: bool = rng.random_bool(0.5);
    let ratio_hit: bool = rng.random_ratio(3, 4); // 3/4 概率为 true
    let byte: u8 = rng.random();
    println!("骰子在 1..=6? {}", (1..=6).contains(&dice));
    println!("浮点在 [0,1)? {}", (0.0..1.0).contains(&unit));
    println!(
        "coin/ratio/byte 类型分别是 bool/bool/u8: {} {} {}",
        coin as u8 <= 1,
        ratio_hit as u8 <= 1,
        byte as u32 <= 255
    );
    // 全局快捷函数：内部也用 rng()
    let quick: u32 = rand::random();
    let _ = quick;
    println!("rand::random() 一行拿到随机 u32 ✓");
    // 元组/数组也能直接随机
    let (a, b): (u8, bool) = rng.random();
    let arr: [u8; 4] = rng.random();
    let _ = (a, b, arr);
    println!("随机元组、数组 ✓");

    step("3. 可复现：带种子的 StdRng");
    let mut r1 = StdRng::seed_from_u64(42);
    let mut r2 = StdRng::seed_from_u64(42);
    let s1: Vec<u32> = (0..5).map(|_| r1.random_range(0..1000)).collect();
    let s2: Vec<u32> = (0..5).map(|_| r2.random_range(0..1000)).collect();
    println!("相同种子 → 相同序列? {}", s1 == s2);
    let mut r3 = StdRng::seed_from_u64(43);
    let s3: Vec<u32> = (0..5).map(|_| r3.random_range(0..1000)).collect();
    println!("不同种子 → 不同序列? {}  (理论上有极小概率相同)", s1 != s3);
    println!(
        "序列长度 {}，每个值 < 1000? {}",
        s1.len(),
        s1.iter().all(|&x| x < 1000)
    );

    step("4. 范围与均匀分布 Uniform（要重复抽同一范围时更快）");
    let die = Uniform::new_inclusive(1, 6).unwrap(); // 0.9 起返回 Result
    let rolls: Vec<u8> = die.sample_iter(&mut r1).take(1000).collect();
    println!(
        "1000 次骰子都在 1..=6? {}",
        rolls.iter().all(|r| (1..=6).contains(r))
    );
    let counts = rolls.iter().fold([0usize; 6], |mut c, &r| {
        c[r as usize - 1] += 1;
        c
    });
    println!(
        "六个面都出现过? {}  (总数 {})",
        counts.iter().all(|&c| c > 0),
        counts.iter().sum::<usize>()
    );
    // 浮点范围
    let f: f64 = r1.random_range(-1.0..1.0);
    println!("浮点范围 [-1,1)? {}", (-1.0..1.0).contains(&f));

    step("5. 随机字符串 / 随机 ASCII：Alphanumeric");
    let token: String = (&mut r1)
        .sample_iter(Alphanumeric)
        .take(16)
        .map(char::from)
        .collect();
    println!(
        "16 位 token，长度={} 全是字母数字? {}",
        token.len(),
        token.chars().all(|c| c.is_ascii_alphanumeric())
    );

    step("6. 切片：choose / choose_multiple / shuffle");
    let items = ["红", "绿", "蓝", "黄", "紫"];
    let one = items.choose(&mut r1).unwrap(); // 空切片返回 None
    println!("choose 得到的元素在列表里? {}", items.contains(one));
    let picks: Vec<_> = items.choose_multiple(&mut r1, 3).collect(); // 不重复抽 3 个
    println!(
        "choose_multiple(3) 个数 {}，互不相同? {}",
        picks.len(),
        {
            let mut v = picks.clone();
            v.sort();
            v.dedup();
            v.len() == 3
        }
    );
    let mut deck: Vec<u32> = (1..=10).collect();
    deck.shuffle(&mut r1);
    let mut sorted = deck.clone();
    sorted.sort();
    println!(
        "洗牌后仍是 1..=10 的排列? {}",
        sorted == (1..=10).collect::<Vec<_>>()
    );
    println!("空切片 choose → {:?}", Vec::<i32>::new().choose(&mut r1));

    step("7. 加权抽样 WeightedIndex");
    let names = ["常见", "少见", "稀有"];
    let weights = [80, 19, 1];
    let dist = WeightedIndex::new(weights).unwrap();
    let mut hits = [0u32; 3];
    for _ in 0..10_000 {
        hits[dist.sample(&mut r1)] += 1;
    }
    println!(
        "抽样 1 万次，“常见”最多、“稀有”最少? {}",
        hits[0] > hits[1] && hits[1] > hits[2]
    );
    println!(
        "“常见”的占比在 70%~90%? {}",
        (7000..9000).contains(&hits[0])
    );
    let _ = names;
    println!("全 0 权重: {:?}", WeightedIndex::new([0, 0]).map(|_| ()));
    // choose_weighted：直接在切片上按权重选
    let pick = names.choose_weighted(&mut r1, |_| 1).unwrap();
    println!("choose_weighted 选出的在列表里? {}", names.contains(pick));

    step("8. 其他分布（rand 只带基础分布；正态、泊松等在 rand_distr 这个独立 crate 里）");
    println!(
        "rand::distr 里有: Uniform / StandardUniform / Alphanumeric / Bernoulli / Open01 / OpenClosed01 / weighted::WeightedIndex …"
    );
    let bern = rand::distr::Bernoulli::new(0.3).unwrap();
    let n = (0..10_000).filter(|_| bern.sample(&mut r1)).count();
    println!(
        "Bernoulli(0.3) 1 万次命中数在 2500~3500? {}",
        (2500..3500).contains(&n)
    );

    step("9. 在 trait 约束里接收任意 RNG：函数签名写 impl Rng 或 &mut R");
    fn roll_n<R: Rng + ?Sized>(rng: &mut R, n: usize) -> Vec<u8> {
        (0..n).map(|_| rng.random_range(1..=6)).collect()
    }
    // 业务代码接收 &mut impl Rng，测试里传固定种子，生产里传 rand::rng()
    let a = roll_n(&mut StdRng::seed_from_u64(7), 5);
    let b = roll_n(&mut StdRng::seed_from_u64(7), 5);
    println!("同种子两次调用结果相同? {}", a == b);
    println!(
        "生产环境用 rand::rng() 传入: 长度 {}",
        roll_n(&mut rand::rng(), 3).len()
    );

    step("10. 安全提醒");
    println!("rand::rng() 适合一般随机性。生成密钥、令牌请显式使用 getrandom / OsRng，");
    println!("种子化的 StdRng 完全可预测，绝不能用于安全用途。");
}
