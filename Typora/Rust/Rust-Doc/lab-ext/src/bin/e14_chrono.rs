//! # e14 · chrono：日期、时间、时区偏移、格式化、解析、区间运算
//!
//! 运行：`cargo run -p lab-ext --bin e14_chrono`
//!
//! 观察什么：
//! - chrono 的类型分层：`NaiveDate`/`NaiveTime`/`NaiveDateTime`（不带时区的“墙上时间”）→
//!   `DateTime<Tz>`（带时区，唯一能对应到“一个确定瞬间”的类型）；
//! - `Utc` / `FixedOffset` 是 chrono 自带的两种时区；真正的“Asia/Shanghai”这类 IANA 时区需要
//!   `chrono-tz` 或 `jiff`（本仓库没依赖，文档里有说明）；
//! - 格式化用 strftime 风格（`%Y-%m-%d`），解析用 `parse_from_str`，RFC 3339 / RFC 2822 有专用方法；
//! - `Duration`（`TimeDelta`）是“一段时间”，`DateTime - DateTime` 得到它；月份加减要用 `Months`
//!   （因为一个月多长是不固定的）；
//! - 构造非法日期返回 `None`/`Err`，不会 panic（`from_ymd_opt`）。
//!
//! 为了输出可复现，本演示不打印“现在”的具体值，只打印由固定日期算出的结果；
//! 末尾的“取当前时间”只验证性质（例如年份 >= 2026）。
//!
//! 试着改改：
//! 1. 把 `from_ymd_opt(2026, 2, 29)` 的年份换成 2028（闰年），观察从 `None` 变成 `Some`；
//! 2. 把第 5 步 `Months::new(1)` 的起点改成 1 月 31 日，观察结果落在哪一天（截断到月末）；
//! 3. 把 `%Y-%m-%d` 改成 `%A, %B %e`，观察英文星期和月份名（chrono 默认英文，本地化要 `unstable-locales` 特性）；
//! 4. 把第 7 步的 `+08:00` 换成 `-05:00`，观察同一瞬间在不同偏移下的墙上时间。

use chrono::{
    DateTime, Datelike, Days, Duration, FixedOffset, Local, Months, NaiveDate, NaiveDateTime,
    NaiveTime, TimeZone, Timelike, Utc, Weekday,
};
use serde::{Deserialize, Serialize};

fn step(title: &str) {
    println!("\n── {title} ──");
}

#[derive(Debug, Serialize, Deserialize)]
struct Event {
    title: String,
    // chrono 开启 serde 特性后，DateTime 默认序列化为 RFC 3339 字符串
    at: DateTime<Utc>,
    // NaiveDate 序列化为 "YYYY-MM-DD"
    day: NaiveDate,
}

fn main() {
    step("1. 构造日期：NaiveDate");
    let d = NaiveDate::from_ymd_opt(2026, 11, 17).unwrap();
    println!(
        "{d}  年={} 月={} 日={} 星期={:?} 一年中第{}天",
        d.year(),
        d.month(),
        d.day(),
        d.weekday(),
        d.ordinal()
    );
    println!(
        "2026-02-29 合法吗? {:?}",
        NaiveDate::from_ymd_opt(2026, 2, 29)
    ); // 2026 不是闰年
    println!(
        "2028-02-29 合法吗? {:?}",
        NaiveDate::from_ymd_opt(2028, 2, 29)
    );
    println!("ISO 周: {:?}", d.iso_week());
    println!(
        "是周末? {}",
        matches!(d.weekday(), Weekday::Sat | Weekday::Sun)
    );

    step("2. 时间与日期时间：NaiveTime / NaiveDateTime");
    let t = NaiveTime::from_hms_opt(14, 30, 5).unwrap();
    println!("{t}  时={} 分={} 秒={}", t.hour(), t.minute(), t.second());
    let dt: NaiveDateTime = d.and_time(t);
    println!("{dt}  (没有时区，只是“墙上时间”)");
    println!(
        "到午夜还有 {} 分钟",
        (NaiveTime::from_hms_opt(23, 59, 59).unwrap() - t).num_minutes()
    );

    step("3. 带时区的瞬间：DateTime<Utc> / DateTime<FixedOffset>");
    let utc: DateTime<Utc> = Utc.with_ymd_and_hms(2026, 11, 17, 6, 30, 0).unwrap();
    println!("UTC: {utc}");
    let cst = FixedOffset::east_opt(8 * 3600).unwrap(); // 东八区；west_opt 用于西边
    let local: DateTime<FixedOffset> = utc.with_timezone(&cst);
    println!("+08:00: {local}");
    println!(
        "两者是同一瞬间吗? {}  (时间戳 {} 与 {})",
        utc == local,
        utc.timestamp(),
        local.timestamp()
    );

    step("4. 格式化：strftime 风格");
    println!("{}", local.format("%Y-%m-%d %H:%M:%S"));
    println!("{}", local.format("%Y年%m月%d日 %H时%M分"));
    println!("{}", local.format("%A, %B %e, %Y"));
    println!("{}", local.format("%a %b %d %I:%M %p %z"));
    println!("RFC 3339: {}", local.to_rfc3339());
    println!("RFC 2822: {}", local.to_rfc2822());
    println!("ISO 8601 日期: {}", d.format("%F")); // %F = %Y-%m-%d, %T = %H:%M:%S

    step("5. 日期加减：Duration（定长）vs Days/Months（日历）");
    let start = NaiveDate::from_ymd_opt(2026, 1, 31).unwrap();
    println!("起点 {start}");
    println!("+ 30 天            = {}", start + Duration::days(30));
    println!("+ Days(30)         = {}", start + Days::new(30));
    // 月份加减：目标月份没有那一天时，截断到月末
    println!("+ 1 个月（1/31）   = {}", start + Months::new(1));
    println!("+ 13 个月          = {}", start + Months::new(13));
    println!("- 2 个月           = {}", start - Months::new(2));
    println!(
        "checked_add_months 越界 → {:?}",
        NaiveDate::MAX.checked_add_months(Months::new(1))
    );
    // 两个日期相减得到 TimeDelta
    let a = NaiveDate::from_ymd_opt(2026, 12, 25).unwrap();
    let diff = a - d;
    println!("{d} 到圣诞节还有 {} 天", diff.num_days());

    step("6. 时间差：Duration 的构造与读取");
    let dur = Duration::hours(25) + Duration::minutes(90) + Duration::seconds(30);
    println!(
        "总秒数 {}  总分钟 {}  总小时 {}  总天 {}",
        dur.num_seconds(),
        dur.num_minutes(),
        dur.num_hours(),
        dur.num_days()
    );
    println!("Duration 可以为负: {}", (d - a).num_days());
    // 转标准库 Duration（只能非负）
    println!("to_std: {:?}", Duration::seconds(5).to_std());
    println!(
        "负的 to_std 失败: {}",
        Duration::seconds(-5).to_std().is_err()
    );

    step("7. 同一瞬间在不同偏移下的墙上时间");
    for hours in [-8, 0, 5, 9] {
        let off = FixedOffset::east_opt(hours * 3600).unwrap();
        println!(
            "UTC{hours:+03}: {}",
            utc.with_timezone(&off).format("%m-%d %H:%M")
        );
    }

    step("8. 解析：parse_from_str / parse_from_rfc3339 / str::parse");
    println!("{:?}", NaiveDate::parse_from_str("2026-11-17", "%Y-%m-%d"));
    println!("{:?}", NaiveDate::parse_from_str("17/11/2026", "%d/%m/%Y"));
    println!(
        "{:?}",
        NaiveDateTime::parse_from_str("2026-11-17 08:05:09", "%Y-%m-%d %H:%M:%S")
    );
    println!(
        "{:?}",
        DateTime::parse_from_rfc3339("2026-11-17T08:05:09+09:00")
    );
    // 实现了 FromStr 的类型可以直接 parse
    let p: DateTime<Utc> = "2026-11-17T08:05:09Z".parse().unwrap();
    println!("str::parse → {p}");
    // 失败长什么样
    println!(
        "格式不符: {}",
        NaiveDate::parse_from_str("2026-13-40", "%Y-%m-%d").unwrap_err()
    );
    println!(
        "文本多余: {}",
        NaiveDate::parse_from_str("2026-11-17x", "%Y-%m-%d").unwrap_err()
    );

    step("9. 时间戳互转");
    let ts = 1_800_000_000_i64; // 秒
    let from_ts = DateTime::from_timestamp(ts, 0).unwrap();
    println!("{ts} → {from_ts}");
    println!("毫秒: {}", from_ts.timestamp_millis());

    step("10. 截断与归零：当天 0 点、月初、月末");
    let first_of_month = utc.date_naive().with_day(1).unwrap();
    let last_of_month = first_of_month + Months::new(1) - Days::new(1);
    println!(
        "月初 {first_of_month}  月末 {last_of_month}  本月共 {} 天",
        last_of_month.day()
    );
    let midnight = utc.date_naive().and_hms_opt(0, 0, 0).unwrap();
    println!("当天 0 点（naive）{midnight}");
    println!(
        "本周一 {}",
        d - Days::new(d.weekday().num_days_from_monday() as u64)
    );

    step("11. 与 serde 一起用");
    let ev = Event {
        title: "发布".into(),
        at: utc,
        day: d,
    };
    let json = serde_json::to_string(&ev).unwrap();
    println!("{json}");
    let back: Event = serde_json::from_str(&json).unwrap();
    println!("往返相等? {}", back.at == ev.at && back.day == ev.day);

    step("12. 本地时区与“现在”（只验证性质，不打印具体值）");
    let now_utc = Utc::now();
    let now_local = Local::now();
    println!("现在的年份 >= 2026? {}", now_utc.year() >= 2026);
    println!(
        "Local 与 Utc 是同一瞬间（相差 < 2 秒）? {}",
        (now_local.timestamp() - now_utc.timestamp()).abs() < 2
    );
    // 测量耗时请用 std::time::Instant（单调时钟），不要用 Utc::now() 相减
    let t0 = std::time::Instant::now();
    let _ = (0..1000).sum::<u32>();
    println!(
        "Instant 耗时非负: {}",
        t0.elapsed() >= std::time::Duration::ZERO
    );

    step("13. 比较与排序");
    let mut days = vec![a, d, start];
    days.sort();
    println!("{days:?}");
    println!(
        "最大 = {}  最小 = {}",
        days.iter().max().unwrap(),
        days.iter().min().unwrap()
    );
}
