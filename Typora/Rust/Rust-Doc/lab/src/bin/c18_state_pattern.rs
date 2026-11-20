//! # c18_state_pattern：状态模式的两种写法
//!
//! 运行：`cargo run -p lab --bin c18_state_pattern`
//!
//! 观察：
//! - 第一部分：OO 风格（官方 18-03 的 Post），状态是 `Box<dyn State>`，运行时切换；
//!   注意 `self: Box<Self>` 与 `Option::take()` 的配合。
//! - 第二部分：Rust 风格——每个状态一个类型，非法操作"根本写不出来"（编译期拒绝）。
//! - 第三部分：用 enum 做状态机，最简单也最常用。
//!
//! 试着改改：
//! 1. 在第二部分对 `DraftPost` 调用 `.content()`：E0599（方法不存在）——这正是类型化状态的目的。
//! 2. 在 `Draft::request_review` 里直接返回 `self`，看 OO 版本如何"卡在草稿"。
//! 3. 把 `state.take()` 改成 `self.state.unwrap()`：E0507（无法从 &mut 里移走）。

// ===== 1. OO 风格 =====
mod oo {
    pub struct Post {
        state: Option<Box<dyn State>>,
        content: String,
    }

    impl Post {
        pub fn new() -> Post {
            Post {
                state: Some(Box::new(Draft)),
                content: String::new(),
            }
        }
        pub fn add_text(&mut self, t: &str) {
            self.content.push_str(t);
        }
        pub fn content(&self) -> &str {
            // as_ref：Option<Box<..>> -> Option<&Box<..>>，不拿走所有权
            self.state.as_ref().unwrap().content(self)
        }
        pub fn request_review(&mut self) {
            // take：把状态暂时拿出来，消耗旧状态产生新状态
            if let Some(s) = self.state.take() {
                self.state = Some(s.request_review());
            }
        }
        pub fn approve(&mut self) {
            if let Some(s) = self.state.take() {
                self.state = Some(s.approve());
            }
        }
    }

    trait State {
        // self: Box<Self> —— 只有持有 Box 的调用者才能调，调用后旧状态被消耗
        fn request_review(self: Box<Self>) -> Box<dyn State>;
        fn approve(self: Box<Self>) -> Box<dyn State>;
        fn content<'a>(&self, _post: &'a Post) -> &'a str {
            ""
        }
    }
    struct Draft;
    struct Pending;
    struct Published;
    impl State for Draft {
        fn request_review(self: Box<Self>) -> Box<dyn State> {
            Box::new(Pending)
        }
        fn approve(self: Box<Self>) -> Box<dyn State> {
            self
        }
    }
    impl State for Pending {
        fn request_review(self: Box<Self>) -> Box<dyn State> {
            self
        }
        fn approve(self: Box<Self>) -> Box<dyn State> {
            Box::new(Published)
        }
    }
    impl State for Published {
        fn request_review(self: Box<Self>) -> Box<dyn State> {
            self
        }
        fn approve(self: Box<Self>) -> Box<dyn State> {
            self
        }
        fn content<'a>(&self, post: &'a Post) -> &'a str {
            &post.content
        }
    }
}

// ===== 2. 类型编码状态 =====
mod typed {
    pub struct Post {
        content: String,
    }
    pub struct DraftPost {
        content: String,
    }
    pub struct PendingReviewPost {
        content: String,
    }
    impl Post {
        #[allow(clippy::new_ret_no_self)] // 故意：new 返回"草稿"状态类型而不是 Post
        pub fn new() -> DraftPost {
            DraftPost {
                content: String::new(),
            }
        }
        pub fn content(&self) -> &str {
            &self.content
        }
    }
    impl DraftPost {
        pub fn add_text(&mut self, t: &str) {
            self.content.push_str(t);
        }
        // 消耗 self：旧的草稿变量在调用后不能再用（所有权就是状态机）
        pub fn request_review(self) -> PendingReviewPost {
            PendingReviewPost {
                content: self.content,
            }
        }
    }
    impl PendingReviewPost {
        pub fn approve(self) -> Post {
            Post {
                content: self.content,
            }
        }
    }
}

// ===== 3. enum 状态机 =====
#[derive(Debug, Clone, Copy, PartialEq)]
enum Light {
    Red,
    Green,
    Yellow,
}
impl Light {
    fn next(self) -> Light {
        match self {
            Light::Red => Light::Green,
            Light::Green => Light::Yellow,
            Light::Yellow => Light::Red,
        }
    }
}

fn main() {
    println!("== 1. OO 风格 ==");
    let mut post = oo::Post::new();
    post.add_text("今天吃了沙拉");
    println!("  草稿: {:?}", post.content());
    post.request_review();
    println!("  待审: {:?}", post.content());
    post.approve();
    println!("  已发布: {:?}", post.content());

    println!("== 2. 类型编码状态 ==");
    let mut draft = typed::Post::new();
    draft.add_text("今天吃了沙拉");
    let pending = draft.request_review();
    // println!("{}", draft.content()); // ← draft 已被移动；且 DraftPost 没有 content()
    let post = pending.approve();
    println!("  已发布: {:?}", post.content());

    println!("== 3. enum 状态机 ==");
    let mut l = Light::Red;
    for _ in 0..4 {
        print!("{l:?} -> ");
        l = l.next();
    }
    println!("{l:?}");
}
