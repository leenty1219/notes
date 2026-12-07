---
title: "kSecCSBasicValidateOnly"
path: /documentation/security/kseccsbasicvalidateonly
url: https://developer.apple.com/documentation/security/kseccsbasicvalidateonly
kind: var
module: Security
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# kSecCSBasicValidateOnly

*Global Variable*

Do not validate either the main executable or the bundle resources, if any.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
var kSecCSBasicValidateOnly: UInt32 { get }
```

## Discussion

This flag is the bitwise OR of the [`kSecCSDoNotValidateExecutable`](kseccsdonotvalidateexecutable.md) and [`kSecCSDoNotValidateResources`](kseccsdonotvalidateresources.md) flags.
