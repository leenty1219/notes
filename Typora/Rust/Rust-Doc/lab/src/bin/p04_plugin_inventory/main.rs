//! # p04_plugin_inventory：旗舰小项目——带插件的背包系统
//!
//! 运行：`cargo run -p lab --bin p04_plugin_inventory`
//!
//! 综合练习第 10 章的全部内容：
//! * **泛型**：`Inventory<const CAP: usize>`、`top_by<K: Ord, F>`、`find_all<T>`、`Registry::register<P>`
//! * **trait / trait 对象**：`trait Item`（`Box<dyn Item>`、`&dyn Item`、`as_any` 向下转型）、`trait Plugin`（`Box<dyn Plugin + 'a>`）
//! * **trait bound / where / blanket impl**：`FnPlugin<F> where F: FnMut`、`ItemIterExt for I`
//! * **生命周期**：插件借用外部日志 `WeightLimit<'a>`；自定义迭代器 `Iter<'a>`；`impl Iterator + '_`
//! * **标准 trait**：`Add/Sum/Display/Error/IntoIterator/ExactSizeIterator`
//!
//! 文件结构：`item.rs`（物品与金额）、`plugin.rs`（插件与注册表）、`inventory.rs`（背包与迭代器）。
//!
//! ## 试着改改
//! 1. 新写一个 `Plugin`（例如“每种类型最多 2 件”），用 `registry.register(..)` 注册，观察 `[步骤2]` 的结果变化。
//! 2. 把 `WeightLimit` 的 `log` 借用换成 `Rc<RefCell<..>>`，对比生命周期标注带来的差异（`Registry<'a>` 还需要 `'a` 吗？）。
//! 3. 在 `main` 里把 `log` 的声明挪到 `registry` 之后：E0597（`log` 活得比 `registry` 短）。
//! 4. 给 `Item` trait 增加 `fn clone_box(&self) -> Self;`：E0038；改成 `-> Box<dyn Item>` 就合法了。
//! 5. 把 `Inventory<4>` 改成 `Inventory<2>`：看 `[步骤2]` 的“背包已满”提前出现。

mod inventory;
mod item;
mod plugin;

use inventory::{Inventory, ItemIterExt};
use item::{Gem, Item, Money, Potion, Weapon};
use plugin::{Counter, FnPlugin, Log, Registry, Verdict, WeightLimit};

fn main() {
    println!("[步骤1] 准备插件：重量限制（借用外部日志）+ 计数器 + 闭包插件");
    let log: Log = Log::default(); // 必须比 registry 先声明，才活得比它久
    let mut registry = Registry::default();
    let mut banned_calls = 0;
    registry
        .register(WeightLimit { max: 12, log: &log })
        .register(Counter::default())
        .register(FnPlugin {
            name: "no-cursed",
            f: |item: &dyn Item| {
                banned_calls += 1; // 闭包还捕获了局部变量（可变借用）
                if item.name().contains("诅咒") {
                    Verdict::Deny("带诅咒的物品".into())
                } else {
                    Verdict::Allow
                }
            },
        });
    println!("  已注册：{:?}", registry.names().collect::<Vec<_>>());

    println!("[步骤2] 往 Inventory<4> 里加物品");
    let mut inv: Inventory<4> = Inventory::new();
    let results = [
        (
            "铁剑",
            inv.add(
                Weapon {
                    name: "铁剑".into(),
                    damage: 7,
                    weight: 8,
                },
                &mut registry,
            ),
        ),
        (
            "治疗药水",
            inv.add(
                Potion {
                    name: "治疗药水",
                    heal: 50,
                },
                &mut registry,
            ),
        ),
        (
            "红宝石",
            inv.add(
                Gem {
                    name: "红宝石".into(),
                    carat: 3,
                },
                &mut registry,
            ),
        ),
        (
            "巨斧",
            inv.add(
                Weapon {
                    name: "巨斧".into(),
                    damage: 20,
                    weight: 9,
                },
                &mut registry,
            ),
        ),
        (
            "诅咒戒指",
            inv.add(
                Gem {
                    name: "诅咒戒指".into(),
                    carat: 1,
                },
                &mut registry,
            ),
        ),
        (
            "小刀",
            inv.add(
                Weapon {
                    name: "小刀".into(),
                    damage: 2,
                    weight: 1,
                },
                &mut registry,
            ),
        ),
        (
            "蓝宝石",
            inv.add(
                Gem {
                    name: "蓝宝石".into(),
                    carat: 2,
                },
                &mut registry,
            ),
        ),
    ];
    for (name, r) in &results {
        match r {
            Ok(()) => println!("  + {name}"),
            Err(e) => println!("  x {name}：{e}"),
        }
    }
    println!(
        "  总重量 = {}，物品数 = {}",
        inv.total_weight(),
        inv.iter().len()
    );

    println!("[步骤3] 遍历：for item in &inv（IntoIterator for &Inventory）");
    for item in &inv {
        println!(
            "  {:<6} {:<4} 重{} 值{}",
            item.name(),
            item.kind(),
            item.weight(),
            item.value()
        );
    }

    println!("[步骤4] 迭代器扩展：total_value / heavier_than / top_by");
    println!("  全部价值 = {}", inv.iter().total_value());
    println!("  重量>1 的价值 = {}", inv.heavier_than(1).total_value());
    let top: Vec<_> = inv
        .top_by(2, |i| i.value())
        .iter()
        .map(|i| i.name().to_string())
        .collect();
    println!("  最值钱的 2 件 = {top:?}");

    println!("[步骤5] 向下转型：只取武器，读取武器独有的字段");
    for w in inv.find_all::<Weapon>() {
        println!("  武器 {} 伤害 {}", w.name, w.damage);
    }
    println!("  宝石数 = {}", inv.find_all::<Gem>().len());

    println!("[步骤6] 自检（assert）");
    assert_eq!(inv.iter().total_value(), Money(70 + 100 + 300 + 20));
    assert!(log.borrow().iter().any(|l| l.contains("超重")));
    println!("  OK：断言通过");

    drop(inv);
    println!("[步骤7] 插件留下的日志（外部 `log` 在插件里被借用写入）");
    drop(registry); // 释放对 log / banned_calls 的借用
    for line in log.borrow().iter() {
        println!("  日志：{line}");
    }
    println!("  闭包插件被询问次数 = {banned_calls}");
}
