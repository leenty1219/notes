---
title: "kSecCSDoNotValidateResources"
path: /documentation/security/kseccsdonotvalidateresources
url: https://developer.apple.com/documentation/security/kseccsdonotvalidateresources
kind: var
module: Security
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# kSecCSDoNotValidateResources

*Global Variable*

Do not validate the presence and contents of all bundle resources (if any).

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
var kSecCSDoNotValidateResources: UInt32 { get }
```

## Discussion

By default, a mismatch in any bundle resource causes validation to fail.
