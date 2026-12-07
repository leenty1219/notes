---
title: "kAuthorizationRightRule"
path: /documentation/security/kauthorizationrightrule
url: https://developer.apple.com/documentation/security/kauthorizationrightrule
kind: var
module: Security
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# kAuthorizationRightRule

*Global Variable*

Indicates a rule delegation key.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
var kAuthorizationRightRule: String { get }
```

## Discussion

Instead of specifying exact behavior, some rules are shipped with the system and may be used as delegate rules. Use this with any of the delegate rule definition constants.
