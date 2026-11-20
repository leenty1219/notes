//! 练习：语义化版本与依赖版本要求（SemVer and Version Requirements）
//!
//! 先读：`docs/ch14-cargo-and-crates-io.md` 的「依赖版本要求」小节（`"1.2.3"` 等价于 `^1.2.3`，0.x 的次版本是破坏边界）。

/// 语义化版本号 `major.minor.patch`。字段的声明顺序决定比较大小。
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version {
    pub major: u64,
    pub minor: u64,
    pub patch: u64,
}

/// 解析恰好三段的数字版本，例如 "1.2.3"。段数不对或含非数字时返回 `None`。
pub fn parse_version(s: &str) -> Option<Version> {
    let parts: Vec<&str> = s.split('.').collect();
    if parts.len() != 3 {
        return None;
    }
    Some(Version {
        major: parts[0].parse().ok()?,
        minor: parts[1].parse().ok()?,
        patch: parts[2].parse().ok()?,
    })
}

/// 判断版本 `v` 是否满足要求 `req`，规则与 Cargo 默认的 `^` 相同：
/// `v >= req`，并且：req 的主版本大于 0 时主版本必须相同；
/// req 的主版本为 0 时主版本和次版本都必须相同。
pub fn is_compatible(req: &Version, v: &Version) -> bool {
    if v < req {
        return false;
    }
    if req.major > 0 {
        v.major == req.major
    } else {
        v.major == 0 && v.minor == req.minor
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ver(major: u64, minor: u64, patch: u64) -> Version {
        Version { major, minor, patch }
    }

    #[test]
    fn parses_three_parts() {
        assert_eq!(parse_version("1.2.3"), Some(ver(1, 2, 3)));
    }

    #[test]
    fn rejects_wrong_shapes() {
        assert_eq!(parse_version("1.2"), None);
        assert_eq!(parse_version("1.x.3"), None);
        assert_eq!(parse_version("1.2.3.4"), None);
    }

    #[test]
    fn caret_for_one_x() {
        let req = ver(1, 2, 3);
        assert!(is_compatible(&req, &ver(1, 5, 0)));
        assert!(!is_compatible(&req, &ver(2, 0, 0)));
        assert!(!is_compatible(&req, &ver(1, 2, 2)));
    }

    #[test]
    fn caret_for_zero_x_locks_minor() {
        let req = ver(0, 2, 3);
        assert!(is_compatible(&req, &ver(0, 2, 9)));
        assert!(!is_compatible(&req, &ver(0, 3, 0)));
    }
}
