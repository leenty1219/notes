---
title: "kSecAttrGeneric"
path: /documentation/security/ksecattrgeneric
url: https://developer.apple.com/documentation/security/ksecattrgeneric
kind: var
module: Security
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# kSecAttrGeneric

*Global Variable*

A key whose value indicates the item’s user-defined attributes.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
let kSecAttrGeneric: CFString
```

## Discussion

The corresponding value is of type [`CFData`](../corefoundation/cfdata.md) and contains a user-defined attribute. Items of class [`kSecClassGenericPassword`](ksecclassgenericpassword.md) have this attribute.
