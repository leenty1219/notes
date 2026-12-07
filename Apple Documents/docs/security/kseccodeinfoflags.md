---
title: "kSecCodeInfoFlags"
path: /documentation/security/kseccodeinfoflags
url: https://developer.apple.com/documentation/security/kseccodeinfoflags
kind: var
module: Security
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# kSecCodeInfoFlags

*Global Variable*

A key whose value indicates the static (on-disk) state of the object.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
let kSecCodeInfoFlags: CFString
```

## Discussion

The value is a [`CFNumber`](../corefoundation/cfnumber.md). See [`SecCodeSignatureFlags`](seccodesignatureflags.md) for a list of possible values.
