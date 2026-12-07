---
title: "kSecCSCheckAllArchitectures"
path: /documentation/security/kseccscheckallarchitectures
url: https://developer.apple.com/documentation/security/kseccscheckallarchitectures
kind: var
module: Security
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# kSecCSCheckAllArchitectures

*Global Variable*

For multi-architecture (universal) Mach-O programs, validate all architectures included.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
var kSecCSCheckAllArchitectures: UInt32 { get }
```

## Discussion

By default, only the native architecture is validated.
