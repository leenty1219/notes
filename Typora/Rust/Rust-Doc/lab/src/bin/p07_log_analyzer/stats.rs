//! 统计:用 HashMap / BTreeMap / Vec + entry API + sort_by 汇总日志。

use crate::model::{Level, LogEntry, Timestamp};
use std::collections::{BTreeMap, HashMap};

/// 单个服务的汇总
#[derive(Debug, Default)]
pub struct ServiceStats {
    pub total: usize,
    pub warns: usize,
    pub errors: usize,
    pub latencies: Vec<u32>,
}

impl ServiceStats {
    pub fn avg_latency(&self) -> Option<f64> {
        if self.latencies.is_empty() {
            return None; // 没有样本时不要除以零
        }
        let sum: u64 = self.latencies.iter().map(|&x| u64::from(x)).sum();
        Some(sum as f64 / self.latencies.len() as f64)
    }

    /// 最近秩(nearest-rank)百分位:p 取 0.0..=1.0
    pub fn percentile(&self, p: f64) -> Option<u32> {
        if self.latencies.is_empty() {
            return None;
        }
        let mut v = self.latencies.clone();
        v.sort_unstable();
        let rank = ((p * v.len() as f64).ceil() as usize).clamp(1, v.len());
        Some(v[rank - 1])
    }

    pub fn error_rate(&self) -> f64 {
        if self.total == 0 {
            0.0
        } else {
            self.errors as f64 / self.total as f64
        }
    }
}

/// 整份报告。`'a` 表示 `slowest` 里借用了输入的 `LogEntry`,不复制
#[derive(Debug)]
pub struct Report<'a> {
    pub total: usize,
    pub range: Option<(Timestamp, Timestamp)>,
    pub by_level: BTreeMap<Level, usize>,
    pub by_service: HashMap<String, ServiceStats>,
    pub errors_by_hour: BTreeMap<u8, usize>,
    pub top_errors: Vec<(String, usize)>,
    pub slowest: Vec<&'a LogEntry>,
}

pub fn analyze(entries: &[LogEntry], top: usize) -> Report<'_> {
    let mut by_level: BTreeMap<Level, usize> = BTreeMap::new();
    let mut by_service: HashMap<String, ServiceStats> = HashMap::new();
    let mut errors_by_hour: BTreeMap<u8, usize> = BTreeMap::new();
    let mut error_templates: HashMap<String, usize> = HashMap::new();

    for e in entries {
        // entry + or_insert:计数的标准写法
        *by_level.entry(e.level).or_insert(0) += 1;

        // entry + or_default:值类型实现了 Default(ServiceStats 派生了),省去手写初始值
        let s = by_service.entry(e.service.clone()).or_default();
        s.total += 1;
        match e.level {
            Level::Warn => s.warns += 1,
            Level::Error => {
                s.errors += 1;
                *errors_by_hour.entry(e.ts.hour).or_default() += 1;
                *error_templates.entry(e.template()).or_default() += 1;
            }
            Level::Debug | Level::Info => {}
        }
        if let Some(ms) = e.latency_ms {
            s.latencies.push(ms);
        }
    }

    // 最大 / 最小时间戳:Timestamp 派生了 Ord,可以直接 min/max
    let range = entries
        .iter()
        .map(|e| e.ts)
        .min()
        .zip(entries.iter().map(|e| e.ts).max());

    // HashMap 无序 → 转成 Vec 再排序:次数降序,次数相同按文本升序,保证输出稳定
    let mut top_errors: Vec<(String, usize)> = error_templates.into_iter().collect();
    top_errors.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    top_errors.truncate(top);

    // 最慢的 top 条请求:对引用排序,不克隆 LogEntry
    let mut with_latency: Vec<&LogEntry> =
        entries.iter().filter(|e| e.latency_ms.is_some()).collect();
    with_latency.sort_by_key(|e| std::cmp::Reverse(e.latency_ms));
    with_latency.truncate(top);

    Report {
        total: entries.len(),
        range,
        by_level,
        by_service,
        errors_by_hour,
        top_errors,
        slowest: with_latency,
    }
}
