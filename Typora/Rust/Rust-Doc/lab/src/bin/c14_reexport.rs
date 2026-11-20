//! # c14_reexport：用 `pub use` 导出方便的公共 API（14.2，对应官方 art 例子）
//!
//! 运行：`cargo run -p lab --bin c14_reexport`
//!
//! 观察：库作者的内部模块树很深（`kinds::PrimaryColor`、`utils::mix`），
//! 但通过 `pub use` 在顶层“再导出”后，使用者只需写 `art::mix`。
//! 这里把 `art` 做成一个内联模块，等价于官方例子里单独的 art crate。
//!
//! 试着改改：
//! 1. 把 `art` 模块里的 `pub use self::kinds::PrimaryColor;` 删掉：
//!    `main` 里 `art::PrimaryColor` 报 E0432/E0433 一类“找不到”错误（看具体写法）。
//! 2. 把 `kinds` 的 `pub mod` 改成 `mod`（私有）但保留顶层 `pub use`：
//!    仍然可以用 `art::PrimaryColor`，但 `art::kinds::PrimaryColor` 报 E0603（模块私有）。
//!    这就是“内部结构随便改，公共 API 保持稳定”的原理。
//! 3. 给 `pub use` 加 `as`：`pub use self::utils::mix as blend;`，调用处改用 `art::blend`。
//! 4. 在 `art` 里加 `#[doc(inline)]` 到 `pub use` 前，运行 `cargo doc -p lab --bin c14_reexport --open`
//!    观察文档里项是否出现在顶层页面（bin 目标默认不生成文档，需要加 `--document-private-items` 看到内部项）。

mod art {
    //! 一个建模艺术概念的“库”（内联成模块，便于单文件演示）。

    // 顶层再导出：使用者看到的“门面”
    pub use self::kinds::PrimaryColor;
    pub use self::kinds::SecondaryColor;
    pub use self::utils::mix;

    pub mod kinds {
        /// 红黄蓝三原色。
        #[derive(Debug, Clone, Copy, PartialEq)]
        pub enum PrimaryColor {
            Red,
            Yellow,
            Blue,
        }

        /// 由两种原色混合得到的二次色。
        #[derive(Debug, PartialEq)]
        pub enum SecondaryColor {
            Orange,
            Green,
            Purple,
        }
    }

    pub mod utils {
        use super::kinds::{PrimaryColor, SecondaryColor};

        /// 混合两种原色。相同颜色无法得到二次色，返回 `None`。
        pub fn mix(c1: PrimaryColor, c2: PrimaryColor) -> Option<SecondaryColor> {
            use PrimaryColor::*;
            match (c1, c2) {
                (Red, Yellow) | (Yellow, Red) => Some(SecondaryColor::Orange),
                (Yellow, Blue) | (Blue, Yellow) => Some(SecondaryColor::Green),
                (Red, Blue) | (Blue, Red) => Some(SecondaryColor::Purple),
                _ => None,
            }
        }
    }
}

// 没有再导出时，使用者得这样写（又长又暴露内部结构）：
use art::kinds::PrimaryColor as LongPath;
// 有了再导出：
use art::{PrimaryColor, SecondaryColor, mix};

fn main() {
    println!("== 1. 通过再导出的短路径 ==");
    let orange = mix(PrimaryColor::Red, PrimaryColor::Yellow);
    println!("步骤 1: Red + Yellow = {orange:?}");
    println!(
        "步骤 2: 是橙色吗？{}",
        orange == Some(SecondaryColor::Orange)
    );
    println!(
        "步骤 3: Red + Red    = {:?}",
        mix(PrimaryColor::Red, PrimaryColor::Red)
    );

    println!("\n== 2. 长短路径指向同一个类型 ==");
    // LongPath::Blue 与 PrimaryColor::Blue 是同一个枚举变体
    let same = LongPath::Blue == PrimaryColor::Blue;
    println!("步骤 4: art::kinds::PrimaryColor::Blue == art::PrimaryColor::Blue ? {same}");
    println!(
        "步骤 5: Blue + Yellow = {:?}",
        art::utils::mix(LongPath::Blue, PrimaryColor::Yellow)
    );
}
