---
title: "kSecCSDynamicInformation"
path: /documentation/security/kseccsdynamicinformation
url: https://developer.apple.com/documentation/security/kseccsdynamicinformation
kind: var
module: Security
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# kSecCSDynamicInformation

*Global Variable*

Dynamic validity information about running code.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
var kSecCSDynamicInformation: UInt32 { get }
```

## Discussion

This information cannot be returned for code on disk (represented by a [`SecStaticCode`](secstaticcode.md) object).
