---
title: "kSecCodeInfoPlatformIdentifier"
path: /documentation/security/kseccodeinfoplatformidentifier
url: https://developer.apple.com/documentation/security/kseccodeinfoplatformidentifier
kind: var
module: Security
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# kSecCodeInfoPlatformIdentifier

*Global Variable*

A key whose value identifies the operating system release with which the code is associated, if any.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
let kSecCodeInfoPlatformIdentifier: CFString
```

## Discussion

If this code was signed as part of an operating system release, the value identifies that release.
