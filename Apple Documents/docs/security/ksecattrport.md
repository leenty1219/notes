---
title: "kSecAttrPort"
path: /documentation/security/ksecattrport
url: https://developer.apple.com/documentation/security/ksecattrport
kind: var
module: Security
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# kSecAttrPort

*Global Variable*

A key whose value indicates the item’s port.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
let kSecAttrPort: CFString
```

## Discussion

The corresponding value is of type [`CFNumber`](../corefoundation/cfnumber.md) and represents an Internet port number. Items of class [`kSecClassInternetPassword`](ksecclassinternetpassword.md) have this attribute.
