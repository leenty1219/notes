---
title: "kSecAttrIsSensitive"
path: /documentation/security/ksecattrissensitive
url: https://developer.apple.com/documentation/security/ksecattrissensitive
kind: var
module: Security
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# kSecAttrIsSensitive

*Global Variable*

A key whose value indicates the item’s sensitivity.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
let kSecAttrIsSensitive: CFString
```

## Discussion

The corresponding value is of type [`CFBoolean`](../corefoundation/cfboolean.md). When set to [`kCFBooleanTrue`](../corefoundation/kcfbooleantrue.md), the item can only be exported in an encrypted format. Items of class [`kSecClassKey`](ksecclasskey.md) have this attribute.
