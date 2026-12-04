//! # c11_mock_trait：用 trait 手写 mock，隔离外部依赖
//!
//! ```text
//! cargo run  -p lab --bin c11_mock_trait
//! cargo test -p lab --bin c11_mock_trait
//! ```
//!
//! ## 观察什么
//! - 业务代码 `AlertService` 只依赖 trait（`Notifier`、`Clock`），不知道背后是真的还是假的。
//! - 正式运行用 `ConsoleNotifier`（打印到屏幕），测试里换成 `MockNotifier`：记录调用、可以注入失败。
//! - `RefCell` 让 mock 在 `&self` 方法里也能记录调用（内部可变性，见第 15 章）。
//!
//! ## 试着改改
//! 1. 把 `AlertService::check` 的阈值比较从 `>` 改成 `>=`，跑测试，看哪一个测试名失败（边界值测试的价值）。
//! 2. 在 `MockNotifier::send` 里删掉 `self.sent.borrow_mut().push(...)`，观察 `sends_alert_when_hot` 失败。
//! 3. 把 `Notifier::send` 的 `&self` 改成 `&mut self`：编译器会在 `AlertService` 持有 `&N` 的地方报 E0596，
//!    体会“trait 方法签名决定了 mock 的写法”。
//! 4. 试试给 `Clock` 再写一个 `MockClock`，让夜间（22 点后）不发送告警。

/// 外部依赖 1：通知渠道（真实世界里是邮件 / 短信 / 推送）
trait Notifier {
    fn send(&self, msg: &str) -> Result<(), String>;
}

/// 外部依赖 2：时钟（真实世界里读系统时间，测试里不想等到晚上）
trait Clock {
    fn hour(&self) -> u32;
}

struct ConsoleNotifier;

impl Notifier for ConsoleNotifier {
    fn send(&self, msg: &str) -> Result<(), String> {
        println!("[通知] {msg}");
        Ok(())
    }
}

struct FixedClock(u32);

impl Clock for FixedClock {
    fn hour(&self) -> u32 {
        self.0
    }
}

/// 业务逻辑：温度超过阈值就告警；夜间（22:00-06:00）静默
struct AlertService<'a, N: Notifier, C: Clock> {
    notifier: &'a N,
    clock: &'a C,
    threshold: f64,
}

impl<N: Notifier, C: Clock> AlertService<'_, N, C> {
    fn check(&self, temp: f64) -> Result<bool, String> {
        let h = self.clock.hour();
        let quiet = !(6..22).contains(&h);
        if temp > self.threshold && !quiet {
            self.notifier.send(&format!("温度 {temp:.1}℃ 超过阈值"))?;
            Ok(true)
        } else {
            Ok(false)
        }
    }
}

fn main() {
    println!("== 1. 真实依赖：打印到控制台 ==");
    let notifier = ConsoleNotifier;
    let clock = FixedClock(14);
    let svc = AlertService {
        notifier: &notifier,
        clock: &clock,
        threshold: 30.0,
    };
    println!("check(25.0) = {:?}", svc.check(25.0));
    println!("check(35.5) = {:?}", svc.check(35.5));

    println!("\n== 2. 夜间静默 ==");
    let night = FixedClock(23);
    let svc = AlertService {
        notifier: &notifier,
        clock: &night,
        threshold: 30.0,
    };
    println!("check(35.5) at 23:00 = {:?}", svc.check(35.5));

    println!("\n请运行 `cargo test -p lab --bin c11_mock_trait` 看 mock 如何在测试里工作");
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    /// 手写 mock：记录收到的消息，并可以指定“发送失败”
    struct MockNotifier {
        sent: RefCell<Vec<String>>,
        fail: bool,
    }

    impl MockNotifier {
        fn new(fail: bool) -> Self {
            MockNotifier {
                sent: RefCell::new(Vec::new()),
                fail,
            }
        }
    }

    impl Notifier for MockNotifier {
        fn send(&self, msg: &str) -> Result<(), String> {
            if self.fail {
                return Err("网络不可用".to_string());
            }
            self.sent.borrow_mut().push(msg.to_owned());
            Ok(())
        }
    }

    fn service<'a>(
        n: &'a MockNotifier,
        c: &'a FixedClock,
    ) -> AlertService<'a, MockNotifier, FixedClock> {
        AlertService {
            notifier: n,
            clock: c,
            threshold: 30.0,
        }
    }

    #[test]
    fn sends_alert_when_hot() {
        let (n, c) = (MockNotifier::new(false), FixedClock(12));
        assert_eq!(service(&n, &c).check(31.0), Ok(true));
        assert_eq!(n.sent.borrow().len(), 1);
        assert!(n.sent.borrow()[0].contains("31.0"));
    }

    #[test]
    fn no_alert_at_threshold() {
        // 边界：恰好等于阈值不告警
        let (n, c) = (MockNotifier::new(false), FixedClock(12));
        assert_eq!(service(&n, &c).check(30.0), Ok(false));
        assert!(n.sent.borrow().is_empty());
    }

    #[test]
    fn quiet_at_night() {
        let n = MockNotifier::new(false);
        for hour in [22, 23, 0, 5] {
            let c = FixedClock(hour);
            assert_eq!(service(&n, &c).check(99.0), Ok(false), "hour = {hour}");
        }
        assert!(n.sent.borrow().is_empty());
    }

    #[test]
    fn notifier_failure_is_propagated() {
        let (n, c) = (MockNotifier::new(true), FixedClock(12));
        assert_eq!(service(&n, &c).check(40.0), Err("网络不可用".to_string()));
    }
}
