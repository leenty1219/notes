//! 练习：trait、默认实现与 trait 对象（Traits, Default Methods and Trait Objects）
//!
//! 先读：`docs/ch10-traits.md` 的「定义 trait」「默认实现」「把 trait 用作参数」，以及 trait 对象（`dyn Trait`）一节。

pub trait Summary {
    fn author(&self) -> String;

    fn summarize(&self) -> String {
        format!("(Read more from {}...)", self.author())
    }
}

pub struct Article {
    pub by: String,
}

impl Summary for Article {
    fn author(&self) -> String {
        self.by.clone()
    }
}

pub struct Tweet {
    pub user: String,
}

impl Summary for Tweet {
    /// 推文的作者写成 `@用户名`，例如 user 为 "ferris" 时得到 "@ferris"。
    fn author(&self) -> String {
        format!("@{}", self.user)
    }
}

/// 返回 "Breaking news! " 加上 `item.summarize()` 的结果。参数使用 `impl Trait` 写法。
pub fn notify(item: &impl Summary) -> String {
    format!("Breaking news! {}", item.summarize())
}

/// 对每个元素调用 `summarize`，收集成 `Vec<String>`。元素类型是 trait 对象 `Box<dyn Summary>`。
pub fn summarize_all(items: &[Box<dyn Summary>]) -> Vec<String> {
    items.iter().map(|item| item.summarize()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn article() -> Article {
        Article { by: "Ann".to_string() }
    }

    fn tweet() -> Tweet {
        Tweet { user: "ferris".to_string() }
    }

    #[test]
    fn tweet_author_has_at_sign() {
        assert_eq!(tweet().author(), "@ferris");
    }

    #[test]
    fn default_summary_uses_author() {
        assert_eq!(article().summarize(), "(Read more from Ann...)");
        assert_eq!(tweet().summarize(), "(Read more from @ferris...)");
    }

    #[test]
    fn notify_adds_prefix() {
        assert_eq!(notify(&article()), "Breaking news! (Read more from Ann...)");
    }

    #[test]
    fn summarize_all_over_trait_objects() {
        let items: Vec<Box<dyn Summary>> = vec![Box::new(article()), Box::new(tweet())];
        assert_eq!(
            summarize_all(&items),
            vec!["(Read more from Ann...)".to_string(), "(Read more from @ferris...)".to_string()]
        );
    }
}
