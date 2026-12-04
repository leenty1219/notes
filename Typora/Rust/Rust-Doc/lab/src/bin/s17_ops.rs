//! # s17_ops：运算符重载（std::ops）、Index、Deref、Range、ControlFlow
//!
//! 运行：`cargo run -p lab --bin s17_ops`
//! 观察：
//!   - `impl Add for V2` 以及 `impl Add<&V2> for &V2`（对引用重载，避免 move/clone）。
//!   - `AddAssign`（`+=`）、`Neg`、`Mul<f64>` 与 `Mul<V2> for f64`（孤儿规则允许，因为 V2 是本地类型）。
//!   - `Index/IndexMut`：`grid[(r, c)]`；`Deref`：自定义「智能指针」；`Not`、`Shl` 位运算重载。
//!   - Range 家族与 `RangeBounds`；`ControlFlow` 配合 `try_for_each` 提前退出。
//!   - 泛型约束：`T: Add<Output = T> + Copy`。
//!
//! 试着改改：
//! 1. 删掉 `impl Add<&V2> for &V2`，再写 `&a + &b`：E0369 binary operation `+` cannot be applied to type `&V2`。
//! 2. 在 `a + b` 之后再用 `a`：`V2` 没有 Copy 时报 E0382 use of moved value（本例的 V2 是 Copy，改掉 derive 试试）。
//! 3. 给 `Grid` 只实现 `Index` 不实现 `IndexMut`，再写 `g[(0, 0)] = 1`：E0594 cannot assign to data in an index of `Grid`。
//! 4. 给 `impl Mul<V2> for f64` 去掉：`2.0 * v` 报 E0277 cannot multiply `{float}` by `V2`。
//! 5. 把 `impl Deref for Meters` 的 Target 改成 `str`：字段类型对不上，E0308。

use std::collections::BTreeMap;
use std::fmt;
use std::ops::{
    Add, AddAssign, Bound, ControlFlow, Deref, DerefMut, Index, IndexMut, Mul, Neg, Not,
    RangeBounds, Shl, Sub,
};

#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct V2 {
    x: f64,
    y: f64,
}
impl Add for V2 {
    type Output = V2;
    fn add(self, o: V2) -> V2 {
        V2 {
            x: self.x + o.x,
            y: self.y + o.y,
        }
    }
}
// 引用版：&a + &b，不消耗 a、b。标准库对数字也这么做（`&1 + &2` 合法）。
impl Add<&V2> for &V2 {
    type Output = V2;
    fn add(self, o: &V2) -> V2 {
        *self + *o
    }
}
impl Sub for V2 {
    type Output = V2;
    fn sub(self, o: V2) -> V2 {
        V2 {
            x: self.x - o.x,
            y: self.y - o.y,
        }
    }
}
impl Neg for V2 {
    type Output = V2;
    fn neg(self) -> V2 {
        V2 {
            x: -self.x,
            y: -self.y,
        }
    }
}
impl Mul<f64> for V2 {
    type Output = V2;
    fn mul(self, k: f64) -> V2 {
        V2 {
            x: self.x * k,
            y: self.y * k,
        }
    }
}
impl Mul<V2> for f64 {
    type Output = V2; // 左操作数是外部类型 f64，但 V2 是本地的，所以允许
    fn mul(self, v: V2) -> V2 {
        v * self
    }
}
impl AddAssign for V2 {
    fn add_assign(&mut self, o: V2) {
        self.x += o.x;
        self.y += o.y;
    }
}
impl fmt::Display for V2 {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}
// `iter().sum::<V2>()` 需要 Sum
impl std::iter::Sum for V2 {
    fn sum<I: Iterator<Item = V2>>(it: I) -> V2 {
        it.fold(V2::default(), |a, b| a + b)
    }
}

// 泛型：只要 T 能相加。Copy 是为了 `a + b` 后还能继续用；也可改成 `for<'a> &'a T: Add<..>`
fn sum_all<T: Add<Output = T> + Copy + Default>(xs: &[T]) -> T {
    xs.iter().fold(T::default(), |acc, &x| acc + x)
}

// 二维网格：用元组 (行, 列) 做下标
struct Grid {
    w: usize,
    cells: Vec<i32>,
}
impl Index<(usize, usize)> for Grid {
    type Output = i32;
    fn index(&self, (r, c): (usize, usize)) -> &i32 {
        &self.cells[r * self.w + c]
    }
}
impl IndexMut<(usize, usize)> for Grid {
    fn index_mut(&mut self, (r, c): (usize, usize)) -> &mut i32 {
        &mut self.cells[r * self.w + c]
    }
}

// 位标志：Not / BitOr / Shl 重载
#[derive(Debug, Clone, Copy, PartialEq)]
struct Bits(u8);
impl Not for Bits {
    type Output = Bits;
    fn not(self) -> Bits {
        Bits(!self.0)
    }
}
impl std::ops::BitOr for Bits {
    type Output = Bits;
    fn bitor(self, o: Bits) -> Bits {
        Bits(self.0 | o.0)
    }
}
impl Shl<u32> for Bits {
    type Output = Bits;
    fn shl(self, n: u32) -> Bits {
        Bits(self.0 << n)
    }
}

// Deref：让 Meters 「像」 f64 那样使用
struct Meters(f64);
impl Deref for Meters {
    type Target = f64;
    fn deref(&self) -> &f64 {
        &self.0
    }
}
impl DerefMut for Meters {
    fn deref_mut(&mut self) -> &mut f64 {
        &mut self.0
    }
}

// 接受任意范围的函数
fn describe(r: impl RangeBounds<i32>) -> String {
    let lo = match r.start_bound() {
        Bound::Included(n) => format!("[{n}"),
        Bound::Excluded(n) => format!("({n}"),
        Bound::Unbounded => "(-∞".to_string(),
    };
    let hi = match r.end_bound() {
        Bound::Included(n) => format!("{n}]"),
        Bound::Excluded(n) => format!("{n})"),
        Bound::Unbounded => "+∞)".to_string(),
    };
    format!("{lo}, {hi}")
}

// 故意演示 `&a + &b` / `&x + &y`；clippy 的 op_ref 建议去掉引用，但这里正是要展示「引用版运算符」。
#[allow(clippy::op_ref)]
fn main() {
    println!("== 1. 基本运算符 ==");
    let a = V2 { x: 1.0, y: 2.0 };
    let b = V2 { x: 10.0, y: 20.0 };
    println!("a + b = {}", a + b);
    println!("&a + &b = {}（a、b 仍可用: {} {}）", &a + &b, a, b);
    println!("b - a = {}, -a = {}", b - a, -a);
    println!("a * 3 = {}, 3 * a = {}", a * 3.0, 3.0 * a);
    let mut c = a;
    c += b;
    c += b;
    println!("c += b 两次 = {}", c);
    println!("sum() = {}", [a, b, c].into_iter().sum::<V2>());
    println!(
        "泛型 sum_all(i32) = {}, sum_all(f64) = {}, sum_all(V2 需 Default+Copy) = {}",
        sum_all(&[1, 2, 3]),
        sum_all(&[0.5, 0.25]),
        sum_all(&[a, b])
    );

    println!("\n== 2. 数字也是同一套 trait：对引用也能用 ==");
    let (x, y) = (5, 7);
    println!(
        "&x + &y = {}, &x * y = {}, x + &y = {}",
        &x + &y,
        &x * y,
        x + &y
    );
    println!(
        "String + &str = {}（左边被 move）",
        String::from("ab") + "cd"
    );
    println!("Duration * u32 / u32 见 s15_time；Instant - Instant = Duration");

    println!("\n== 3. Index / IndexMut ==");
    let mut g = Grid {
        w: 3,
        cells: vec![0; 6],
    };
    g[(1, 2)] = 42;
    g[(0, 0)] += 7;
    println!(
        "g[(1,2)] = {}, g[(0,0)] = {}, 全部 = {:?}",
        g[(1, 2)],
        g[(0, 0)],
        g.cells
    );
    let mut m: BTreeMap<&str, i32> = BTreeMap::new();
    m.insert("k", 1);
    println!(
        "HashMap/BTreeMap 的 Index（不存在会 panic）：m[\"k\"] = {}",
        m["k"]
    );

    println!("\n== 4. 位运算重载 ==");
    println!(
        "{:?} {:?} {:?}",
        !Bits(0b0000_1111),
        Bits(1) | Bits(4),
        Bits(1) << 3
    );

    println!("\n== 5. Deref：自动解引用与方法查找 ==");
    let mut d = Meters(3.5);
    println!(
        "*d = {}, d.sqrt() = {:.4}, d.floor() = {}",
        *d,
        d.sqrt(),
        d.floor()
    ); // 方法调用自动 deref
    *d += 1.0; // DerefMut
    println!("改后 = {}", *d);
    fn takes_f64(v: &f64) -> f64 {
        *v * 2.0
    }
    println!("&Meters 自动转成 &f64（deref 强制转换）：{}", takes_f64(&d));

    println!("\n== 6. Range 家族 ==");
    let r1 = 1..5; // Range
    let r2 = 1..=5; // RangeInclusive
    let r3 = 3..; // RangeFrom
    let r4 = ..3; // RangeTo
    let r5 = ..=3; // RangeToInclusive
    let r6 = ..; // RangeFull
    println!("{:?} {:?} {:?} {:?} {:?} {:?}", r1, r2, r3, r4, r5, r6);
    println!(
        "len = {}, contains(4) = {}, is_empty = {}",
        r1.len(),
        r1.contains(&4),
        (5..5).is_empty()
    );
    println!(
        "(1..=5) start/end = {} {}, sum = {}",
        r2.start(),
        r2.end(),
        r2.clone().sum::<i32>()
    );
    println!(
        "rev + step_by: {:?}",
        (0..10).rev().step_by(3).collect::<Vec<_>>()
    );
    println!(
        "切片用范围：{:?} {:?} {:?}",
        &[1, 2, 3, 4, 5][1..3],
        &[1, 2, 3, 4, 5][..=1],
        &[1, 2, 3, 4, 5][3..]
    );
    println!(
        "RangeBounds：{} | {} | {} | {}",
        describe(1..5),
        describe(..=3),
        describe(7..),
        describe(..)
    );
    println!(
        "BTreeMap::range 吃 RangeBounds：{:?}",
        (1..=5)
            .map(|i| (i, i * i))
            .collect::<BTreeMap<_, _>>()
            .range(2..4)
            .collect::<Vec<_>>()
    );
    println!(
        "自定义 (Bound, Bound)：{}",
        describe((Bound::Excluded(0), Bound::Included(9)))
    );
    println!("字符范围：{:?}", ('a'..='e').collect::<String>());
    println!("Vec::drain(范围)：{:?}", {
        let mut v = vec![1, 2, 3, 4, 5];
        let d: Vec<_> = v.drain(1..3).collect();
        (d, v)
    });

    println!("\n== 7. ControlFlow：带「提前退出」语义的 Result 兄弟 ==");
    let r = (1..10).try_for_each(|n| {
        if n * n > 20 {
            ControlFlow::Break(n)
        } else {
            ControlFlow::Continue(())
        }
    });
    println!(
        "第一个平方 > 20 的数 = {:?}, is_break = {}",
        r,
        r.is_break()
    );
    println!("break_value = {:?}", r.break_value());
    let r2: ControlFlow<i32> = (1..4).try_for_each(|_| ControlFlow::Continue(()));
    println!("全部通过 = {:?}", r2);
    // 遍历树时常用：回调返回 ControlFlow，递归遇到 Break 就一路 ? 回去
    fn walk(n: u32, f: &mut impl FnMut(u32) -> ControlFlow<u32>) -> ControlFlow<u32> {
        f(n)?; // ControlFlow 也支持 ?
        if n < 20 {
            walk(n * 2, f)?;
            walk(n * 2 + 1, f)?;
        }
        ControlFlow::Continue(())
    }
    let mut seen = Vec::new();
    let res = walk(1, &mut |n| {
        seen.push(n);
        if n == 6 {
            ControlFlow::Break(n)
        } else {
            ControlFlow::Continue(())
        }
    });
    println!("遍历到 6 就停：res = {:?}, 访问顺序 = {:?}", res, seen);
}
