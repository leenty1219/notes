//! # c13_iterator_custom：自己实现 Iterator / IntoIterator / DoubleEndedIterator / ExactSizeIterator
//!
//! 运行：`cargo run -p lab --bin c13_iterator_custom`
//! 测试：`cargo test -p lab --bin c13_iterator_custom`
//!
//! 观察：
//! - 步骤 1：官方书的 `Counter`：只实现 `next`，免费得到几十个适配器/消费者（官方的 zip/skip/map/filter/sum 例子）。
//! - 步骤 2：`size_hint` 与 `ExactSizeIterator`：让 `len()`、`collect` 预分配、`rev().enumerate()` 成为可能。
//! - 步骤 3：`DoubleEndedIterator`：`next_back` 让 `rev()` 可用。
//! - 步骤 4：给自己的集合类型实现 `IntoIterator` 的三个版本：`T`、`&T`、`&mut T`。
//! - 步骤 5：`for x in &stack` / `for x in &mut stack` / `for x in stack` 分别走哪个 impl。
//! - 步骤 6：返回 `impl Iterator<Item = T> + '_`：不暴露具体类型，也不需要 `Box`。
//!
//! ## 试着改改
//! 1. 步骤 1：删掉 `type Item = u32;`：E0046（缺少关联类型 `Item`）。
//! 2. 步骤 3：删掉 `impl DoubleEndedIterator for Countdown` 后调用 `.rev()`：E0277（`Countdown` 不是 `DoubleEndedIterator`）。
//! 3. 步骤 4：只实现 `impl IntoIterator for Stack<T>` 而不实现 `&Stack<T>`，再写 `for x in &stack`：E0277。
//! 4. 步骤 2：把 `size_hint` 改成返回 `(0, None)`（默认值）后观察 `Vec::with_capacity` 之类的预分配信息消失；
//!    把它改成错误的上界，`collect` 之后检查长度，体会“size_hint 只是提示，错了不会 UB 但会误导别人”。
//! 5. 步骤 6：把 `long_words` 改成返回 `Vec<&str>`（末尾 `.collect()`），对比调用处 `.count()` 时多出的分配。

// ---------------------------------------------------------------------------
// 步骤 1：Counter（官方书）
// ---------------------------------------------------------------------------

struct Counter {
    count: u32,
}

impl Counter {
    fn new() -> Counter {
        Counter { count: 0 }
    }
}

impl Iterator for Counter {
    type Item = u32;

    /// 只需要实现这一个方法；产出 1..=5 然后结束。
    fn next(&mut self) -> Option<Self::Item> {
        if self.count < 5 {
            self.count += 1;
            Some(self.count)
        } else {
            None
        }
    }
}

fn step1_counter() {
    println!("== 步骤 1: Counter ==");
    let mut c = Counter::new();
    println!(
        "  手动 next: {:?} {:?} {:?} {:?} {:?} {:?}",
        c.next(),
        c.next(),
        c.next(),
        c.next(),
        c.next(),
        c.next()
    );

    // 官方：把 Counter 和它自己 skip(1) 之后的结果 zip，再相乘，保留能被 3 整除的，求和
    // 对：(1,2) (2,3) (3,4) (4,5) -> 2, 6, 12, 20 -> 保留 6, 12 -> 18
    let sum: u32 = Counter::new()
        .zip(Counter::new().skip(1))
        .map(|(a, b)| a * b)
        .filter(|x| x % 3 == 0)
        .sum();
    println!("  zip/skip/map/filter/sum = {sum}（应为 18）");

    // 因为实现了 Iterator，所有适配器都可以直接用：
    let evens: Vec<u32> = Counter::new().filter(|n| n % 2 == 0).collect();
    println!("  Counter 的偶数: {evens:?}");
    println!(
        "  Counter 最大值 / 个数: {:?} / {}",
        Counter::new().max(),
        Counter::new().count()
    );
}

// ---------------------------------------------------------------------------
// 步骤 2 & 3：ExactSize / DoubleEnded
// ---------------------------------------------------------------------------

/// 半开区间 [low, high) 的迭代器（名字叫 Countdown，因为 `.rev()` 之后就是倒计时）。
/// 内部用两个游标 [front, back)，所以天然是双端的。
struct Countdown {
    front: u32, // 下一个从前面取的值
    back: u32,  // 最后一个还没被取走的值的下一个位置（半开区间）
}

impl Countdown {
    /// 产出 low, low+1, ..., high-1（前向），后向则是 high-1, high-2, ...
    fn range(low: u32, high: u32) -> Self {
        Countdown {
            front: low,
            back: high,
        }
    }
}

impl Iterator for Countdown {
    type Item = u32;
    fn next(&mut self) -> Option<u32> {
        if self.front < self.back {
            let v = self.front;
            self.front += 1;
            Some(v)
        } else {
            None
        }
    }

    /// 精确的 size_hint：下界 = 上界 = 剩余个数。
    fn size_hint(&self) -> (usize, Option<usize>) {
        let n = (self.back - self.front) as usize;
        (n, Some(n))
    }
}

impl DoubleEndedIterator for Countdown {
    fn next_back(&mut self) -> Option<u32> {
        if self.front < self.back {
            self.back -= 1;
            Some(self.back)
        } else {
            None
        }
    }
}

/// 只要 size_hint 精确，就可以空实现 ExactSizeIterator：`len()` 来自 size_hint。
impl ExactSizeIterator for Countdown {}

fn step2_exact_and_double_ended() {
    println!("\n== 步骤 2/3: ExactSizeIterator + DoubleEndedIterator ==");
    let c = Countdown::range(10, 15);
    println!("  size_hint = {:?}，len() = {}", c.size_hint(), c.len());

    println!("  正序: {:?}", Countdown::range(10, 15).collect::<Vec<_>>());
    println!(
        "  rev : {:?}",
        Countdown::range(10, 15).rev().collect::<Vec<_>>()
    );

    // 两头同时取：front 和 back 向中间靠拢，相遇时结束，不会重复
    let mut c = Countdown::range(1, 6);
    println!(
        "  两头夹击: {:?} {:?} {:?} {:?} {:?} {:?}",
        c.next(),
        c.next_back(),
        c.next(),
        c.next_back(),
        c.next(),
        c.next_back()
    );

    // enumerate().rev() 要求 ExactSize + DoubleEnded，因为要知道“最后一个下标是几”
    let v: Vec<_> = Countdown::range(5, 8).enumerate().rev().collect();
    println!("  enumerate().rev(): {v:?}");

    // 标准库其它迭代器的 size_hint 例子
    println!(
        "  (0..10).size_hint()            = {:?}",
        (0..10).size_hint()
    );
    println!(
        "  (0..10).filter(..).size_hint() = {:?}（filter 只知道上界）",
        (0..10).filter(|x| x % 2 == 0).size_hint()
    );
    println!(
        "  repeat(1).size_hint()          = {:?}（无限）",
        std::iter::repeat(1).size_hint()
    );
    println!(
        "  [1,2,3].iter().chain(&[4]).size_hint() = {:?}",
        [1, 2, 3].iter().chain(&[4]).size_hint()
    );
}

// ---------------------------------------------------------------------------
// 步骤 4 & 5：IntoIterator 三件套
// ---------------------------------------------------------------------------

/// 一个朴素的栈，底层是 Vec。
#[derive(Debug)]
struct Stack<T> {
    items: Vec<T>,
}

impl<T> Stack<T> {
    fn new() -> Self {
        Stack { items: Vec::new() }
    }
    fn push(&mut self, t: T) {
        self.items.push(t);
    }
    /// 从栈顶到栈底遍历（只读）
    fn iter(&self) -> impl Iterator<Item = &T> + '_ {
        self.items.iter().rev()
    }
}

// (1) 按值：`for x in stack` —— 消耗栈，产出 T。
impl<T> IntoIterator for Stack<T> {
    type Item = T;
    // 需要一个具体的迭代器类型。偷懒方式：复用标准库的类型。
    type IntoIter = std::iter::Rev<std::vec::IntoIter<T>>;
    fn into_iter(self) -> Self::IntoIter {
        self.items.into_iter().rev()
    }
}

// (2) 按不可变引用：`for x in &stack` —— 产出 &T。
impl<'a, T> IntoIterator for &'a Stack<T> {
    type Item = &'a T;
    type IntoIter = std::iter::Rev<std::slice::Iter<'a, T>>;
    fn into_iter(self) -> Self::IntoIter {
        self.items.iter().rev()
    }
}

// (3) 按可变引用：`for x in &mut stack` —— 产出 &mut T。
impl<'a, T> IntoIterator for &'a mut Stack<T> {
    type Item = &'a mut T;
    type IntoIter = std::iter::Rev<std::slice::IterMut<'a, T>>;
    fn into_iter(self) -> Self::IntoIter {
        self.items.iter_mut().rev()
    }
}

// 顺便让 Stack 能 `.collect()` 和 `.extend()`
impl<T> FromIterator<T> for Stack<T> {
    fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
        Stack {
            items: iter.into_iter().collect(),
        }
    }
}

impl<T> Extend<T> for Stack<T> {
    fn extend<I: IntoIterator<Item = T>>(&mut self, iter: I) {
        self.items.extend(iter);
    }
}

fn step4_into_iterator() {
    println!("\n== 步骤 4/5: 自己的集合实现 IntoIterator x3 ==");
    let mut stack = Stack::new();
    for s in ["底", "中", "顶"] {
        stack.push(s.to_string());
    }
    stack.extend(["更顶".to_string()]);
    println!("  collect/extend 后: {stack:?}");

    print!("  for x in &stack     (产出 &String): ");
    for s in &stack {
        print!("{s} ");
    }
    println!();

    for s in &mut stack {
        s.push('!'); // 产出 &mut String，可就地修改
    }
    println!(
        "  for x in &mut stack (产出 &mut String) 改完: {:?}",
        stack.iter().collect::<Vec<_>>()
    );

    print!("  for x in stack      (产出 String，栈被消耗): ");
    for s in stack {
        print!("{s} ");
    }
    println!();
    // println!("{stack:?}"); // 取消注释 => E0382: borrow of moved value: `stack`
}

// ---------------------------------------------------------------------------
// 步骤 6：返回 impl Iterator
// ---------------------------------------------------------------------------

/// 返回借用了 `text` 的迭代器：不 collect 到中间 Vec，调用方想怎么消费都行。
fn long_words<'a>(text: &'a str, min_len: usize) -> impl Iterator<Item = &'a str> + 'a {
    text.split_whitespace()
        .filter(move |w| w.chars().count() >= min_len)
}

/// 返回 Box<dyn Iterator>：分支返回不同类型的迭代器时使用（代价：一次堆分配 + 动态分发）。
fn numbers(ascending: bool) -> Box<dyn Iterator<Item = i32>> {
    if ascending {
        Box::new(1..=3)
    } else {
        Box::new((1..=3).rev())
    }
}

/// 参数位置：接受任何“能变成迭代器”的东西 —— `impl IntoIterator` 比写死 `&[T]` 或 `Vec<T>` 灵活得多。
fn total_len<I>(items: I) -> usize
where
    I: IntoIterator,
    I::Item: AsRef<str>,
{
    items.into_iter().map(|s| s.as_ref().len()).sum()
}

fn step6_return_impl_iterator() {
    println!("\n== 步骤 6: 返回/接受迭代器 ==");
    let text = "the quick brown fox jumps over the lazy dog";
    let long: Vec<_> = long_words(text, 5).collect();
    println!("  long_words(>=5) = {long:?}");
    println!(
        "  long_words 数量（不分配 Vec）= {}",
        long_words(text, 4).count()
    );

    println!("  numbers(true)  = {:?}", numbers(true).collect::<Vec<_>>());
    println!(
        "  numbers(false) = {:?}",
        numbers(false).collect::<Vec<_>>()
    );

    // 同一个函数既接受 Vec<String>、&[&str]、数组、也接受迭代器：
    println!(
        "  total_len(Vec<String>)  = {}",
        total_len(vec![String::from("ab"), String::from("cde")])
    );
    println!("  total_len(&[&str])      = {}", total_len(["x", "yz"]));
    println!(
        "  total_len(迭代器)        = {}",
        total_len("a b c".split(' '))
    );
}

fn main() {
    step1_counter();
    step2_exact_and_double_ended();
    step4_into_iterator();
    step6_return_impl_iterator();
}

// ---------------------------------------------------------------------------
// 测试：`cargo test -p lab --bin c13_iterator_custom`
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calling_next_directly() {
        let mut counter = Counter::new();
        assert_eq!(counter.next(), Some(1));
        assert_eq!(counter.next(), Some(2));
        assert_eq!(counter.next(), Some(3));
        assert_eq!(counter.next(), Some(4));
        assert_eq!(counter.next(), Some(5));
        assert_eq!(counter.next(), None);
    }

    #[test]
    fn using_other_iterator_trait_methods() {
        let sum: u32 = Counter::new()
            .zip(Counter::new().skip(1))
            .map(|(a, b)| a * b)
            .filter(|x| x % 3 == 0)
            .sum();
        assert_eq!(18, sum);
    }

    #[test]
    fn countdown_is_double_ended_and_exact() {
        let c = Countdown::range(0, 4);
        assert_eq!(c.len(), 4);
        assert_eq!(c.rev().collect::<Vec<_>>(), vec![3, 2, 1, 0]);

        let mut c = Countdown::range(0, 3);
        assert_eq!(c.next(), Some(0));
        assert_eq!(c.next_back(), Some(2));
        assert_eq!(c.next(), Some(1));
        assert_eq!(c.next_back(), None);
        assert_eq!(c.next(), None);
    }

    #[test]
    fn stack_into_iterator_variants() {
        let mut s = Stack::new();
        s.push(1);
        s.push(2);
        s.push(3);
        assert_eq!((&s).into_iter().copied().collect::<Vec<_>>(), vec![3, 2, 1]);
        for x in &mut s {
            *x *= 10;
        }
        assert_eq!(s.into_iter().collect::<Vec<_>>(), vec![30, 20, 10]);
    }

    #[test]
    fn long_words_filters() {
        let v: Vec<_> = long_words("a bb ccc dddd", 3).collect();
        assert_eq!(v, ["ccc", "dddd"]);
    }
}
