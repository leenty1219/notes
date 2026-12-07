---
title: "kSecAttrIsExtractable"
path: /documentation/security/ksecattrisextractable
url: https://developer.apple.com/documentation/security/ksecattrisextractable
kind: var
module: Security
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# kSecAttrIsExtractable

*Global Variable*

A key whose value indicates the item’s extractability.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
let kSecAttrIsExtractable: CFString
```

## Discussion

The corresponding value is of type [`CFBoolean`](../corefoundation/cfboolean.md) and indicates whether the item can be exported from its keychain. Items of class [`kSecClassKey`](ksecclasskey.md) have this attribute.
