---
title: "kSecCSCheckNestedCode"
path: /documentation/security/kseccschecknestedcode
url: https://developer.apple.com/documentation/security/kseccschecknestedcode
kind: var
module: Security
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# kSecCSCheckNestedCode

*Global Variable*

For code in bundle form, locate and recursively check embedded code.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
var kSecCSCheckNestedCode: UInt32 { get }
```

## Discussion

Only code in standard locations is considered.
