//! # c18_typestate_builder：用 PhantomData 做"编译期状态机"
//!
//! 运行：`cargo run -p lab --bin c18_typestate_builder`
//!
//! 观察：
//! - `RequestBuilder<NoUrl>` 没有 `send()`；只有 `RequestBuilder<HasUrl>` 才有。忘了设 URL 是编译错误，不是运行时 panic。
//! - 状态类型是零大小类型（ZST），`PhantomData<S>` 也是零大小，运行时没有任何成本（打印 size_of 验证）。
//! - 第二个例子：门（Door）的 Open/Closed/Locked 状态，非法转换编译期不存在。
//!
//! 试着改改：
//! 1. 在 main 里把 `.url(..)` 那一行删掉再 `.send()`：E0599（`NoUrl` 的 builder 没有 send 方法）。
//! 2. 对 `Door<Locked>` 调用 `.open()`：E0599。
//! 3. 把 `PhantomData<S>` 字段删掉：E0392（参数 S 未被使用）。

use std::marker::PhantomData;
use std::mem::size_of;

// ---- 状态标记类型：没有字段，只当标签 ----
struct NoUrl;
struct HasUrl;

struct RequestBuilder<S> {
    url: Option<String>,
    headers: Vec<(String, String)>,
    _state: PhantomData<S>, // 告诉编译器"我在逻辑上用了 S"，运行时不占空间
}

impl RequestBuilder<NoUrl> {
    fn new() -> Self {
        Self {
            url: None,
            headers: vec![],
            _state: PhantomData,
        }
    }
    // 转换状态：消耗 self，换一个类型参数返回
    fn url(self, u: &str) -> RequestBuilder<HasUrl> {
        RequestBuilder {
            url: Some(u.into()),
            headers: self.headers,
            _state: PhantomData,
        }
    }
}

// 任何状态下都能加 header
impl<S> RequestBuilder<S> {
    fn header(mut self, k: &str, v: &str) -> Self {
        self.headers.push((k.into(), v.into()));
        self
    }
}

impl RequestBuilder<HasUrl> {
    fn send(self) -> String {
        format!("GET {} headers={:?}", self.url.unwrap(), self.headers)
    }
}

// ---- 门 ----
struct Open;
struct Closed;
struct Locked;
struct Door<S>(PhantomData<S>);

impl Door<Closed> {
    fn new() -> Self {
        Door(PhantomData)
    }
    fn open(self) -> Door<Open> {
        println!("  门打开了");
        Door(PhantomData)
    }
    fn lock(self) -> Door<Locked> {
        println!("  门锁上了");
        Door(PhantomData)
    }
}
impl Door<Open> {
    fn close(self) -> Door<Closed> {
        println!("  门关上了");
        Door(PhantomData)
    }
}
impl Door<Locked> {
    fn unlock(self) -> Door<Closed> {
        println!("  门解锁了");
        Door(PhantomData)
    }
}

fn main() {
    println!("== 1. 类型状态 builder ==");
    let req = RequestBuilder::new()
        .header("Accept", "text/plain")
        .url("http://127.0.0.1/")
        .header("X-Trace", "1")
        .send();
    println!("  {req}");

    println!("== 2. 门状态机 ==");
    let d = Door::new().open().close().lock().unlock();
    // d.lock().open(); // ← 编译不过：Door<Locked> 没有 open
    let _ = d;

    println!("== 3. 零成本 ==");
    println!("  size_of::<Door<Open>>() = {}", size_of::<Door<Open>>());
    println!(
        "  size_of::<PhantomData<Locked>>() = {}",
        size_of::<PhantomData<Locked>>()
    );
}
