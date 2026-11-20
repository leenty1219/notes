//! # c13_iterator_lazy：迭代器是惰性的（带副作用打印的演示）
//!
//! 运行：`cargo run -p lab --bin c13_iterator_lazy`
//!
//! 观察：
//! - 步骤 1：只写适配器、不消费 => 一行都不会打印（编译器还会警告 `unused_must_use`，这里用 `let _ =` 压住）。
//! - 步骤 2：消费后，每个元素“流水线式”依次穿过 map -> filter -> map，而不是“先全部 map 完再 filter”。
//! - 步骤 3：短路：`take(2)` / `find` / `any` 只拉取需要的元素，后面的元素根本不会被处理。
//! - 步骤 4：与“急切（eager）”的 Vec 版本对比：先 collect 成中间 Vec 会多做工作。
//! - 步骤 5：无限迭代器 + 惰性：`(1..)` 配合 `take_while` / `find`。
//! - 步骤 6：惰性的陷阱：闭包捕获的变量在“真正消费”时才被读取（延迟求值），以及借用的存活期。
//!
//! ## 试着改改
//! 1. 步骤 1：去掉 `let _ =` 直接写 `v.iter().map(...)`;：warning: unused `Map` that must be used。
//! 2. 步骤 2：把 `filter` 挪到 `map` 前面，观察打印顺序和次数的变化。
//! 3. 步骤 3：把 `.take(2)` 改成 `.take(100)`，观察所有元素都被处理。
//! 4. 步骤 6：在 `let it = ...` 与消费之间尝试修改 `limit`：E0506（闭包借用着 limit）。

fn step1_nothing_happens() {
    println!("== 步骤 1: 只搭流水线，不消费 ==");
    let v = [1, 2, 3];
    // 这行什么都不会打印；不写 `let _ =` 的话编译器会给出 unused_must_use 警告
    let _ = v.iter().map(|x| {
        println!("    map 被调用: {x}");
        x * 2
    });
    println!("  上面没有任何 `map 被调用` 输出：闭包根本没执行");
}

fn step2_pipeline_order() {
    println!("\n== 步骤 2: 流水线式处理（一个元素走完全程再处理下一个）==");
    let v = [1, 2, 3, 4];
    let result: Vec<i32> = v
        .iter()
        .map(|x| {
            println!("    map1  收到 {x}");
            x * 10
        })
        .filter(|x| {
            println!("    filter 检查 {x}");
            x % 20 == 0
        })
        .map(|x| {
            println!("    map2  收到 {x}");
            x + 1
        })
        .collect();
    println!("  结果 {result:?}");
}

fn step3_short_circuit() {
    println!("\n== 步骤 3: 短路 ==");
    let v = [1, 2, 3, 4, 5, 6];

    println!("  -- take(2) --");
    let r: Vec<i32> = v
        .iter()
        .map(|x| {
            println!("    处理 {x}");
            x * x
        })
        .take(2)
        .collect();
    println!("  take(2) 的结果 {r:?}（只处理了前 2 个）");

    println!("  -- find --");
    let r = v
        .iter()
        .inspect(|x| println!("    检查 {x}"))
        .find(|&&x| x == 3);
    println!("  find(==3) 的结果 {r:?}（3 之后的元素没被看）");

    println!("  -- any --");
    let r = v
        .iter()
        .inspect(|x| println!("    检查 {x}"))
        .any(|&x| x > 1);
    println!("  any(>1) 的结果 {r}");
}

fn step4_lazy_vs_eager() {
    println!("\n== 步骤 4: 惰性 vs 急切（先 collect 的坏习惯）==");
    let v = [1, 2, 3, 4, 5, 6, 7, 8];

    // 急切版：每一步都生成一个中间 Vec，即使只需要前 2 个也会把全部处理完
    let mut work = 0;
    let step1: Vec<i32> = v
        .iter()
        .map(|x| {
            work += 1;
            x * 2
        })
        .collect();
    let step2: Vec<i32> = step1.into_iter().filter(|x| x % 4 == 0).collect();
    let eager: Vec<i32> = step2.into_iter().take(2).collect();
    println!("  急切版: 结果 {eager:?}，第一步 map 执行了 {work} 次（还分配了 2 个中间 Vec）");

    // 惰性版：一条链、无中间分配、只做必要的工作
    let mut work = 0;
    let lazy: Vec<i32> = v
        .iter()
        .map(|x| {
            work += 1;
            x * 2
        })
        .filter(|x| x % 4 == 0)
        .take(2)
        .collect();
    println!("  惰性版: 结果 {lazy:?}，map 只执行了 {work} 次");
}

fn step5_infinite() {
    println!("\n== 步骤 5: 无限迭代器 ==");
    // (1..) 是无限的 RangeFrom；惰性使得“先描述再截断”成为可能
    let squares: Vec<u64> = (1..).map(|x: u64| x * x).take_while(|&s| s < 50).collect();
    println!("  小于 50 的平方数 {squares:?}");

    let first = (1..).find(|n: &u32| n.is_multiple_of(7) && n.is_multiple_of(5));
    println!("  第一个同时被 5 和 7 整除的正整数 {first:?}");

    // 无限 + 不截断 = 死循环（或溢出 panic）。下面这行危险，不要取消注释：
    // let _ = (1..).map(|x: u32| x).count();
    // 带 `(1u8..)` 的话 debug 模式会在 255 之后溢出 panic。
}

fn step6_deferred_capture() {
    println!("\n== 步骤 6: 延迟求值与借用 ==");
    let limit = 3;
    let it = (1..=10).filter(|&x| x <= limit); // 此刻还没读 limit 的值，只是借用了它
    // limit += 1; // 取消注释（并把 limit 声明成 mut）=> E0506：it 还借着 limit
    let r: Vec<_> = it.collect(); // 到这里闭包才真正读取 limit
    println!("  limit = {limit}，结果 {r:?}");

    // move 闭包在“创建迭代器”时就拷贝了变量的值：之后外面怎么变都不影响
    let mut threshold = 3;
    let it = (1..=10).filter(move |&x| x <= threshold);
    threshold = 100; // 修改的是外面的变量；闭包里是 3
    let r: Vec<_> = it.collect();
    println!("  move 之后外面改 threshold = {threshold}，结果依然 {r:?}");
}

fn main() {
    step1_nothing_happens();
    step2_pipeline_order();
    step3_short_circuit();
    step4_lazy_vs_eager();
    step5_infinite();
    step6_deferred_capture();
}
