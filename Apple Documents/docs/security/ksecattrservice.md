---
title: "kSecAttrService"
path: /documentation/security/ksecattrservice
url: https://developer.apple.com/documentation/security/ksecattrservice
kind: var
module: Security
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# kSecAttrService

*Global Variable*

A key whose value is a string indicating the item’s service.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
let kSecAttrService: CFString
```

## Discussion

The corresponding value is a string of type [`CFString`](../corefoundation/cfstring.md) that represents the service associated with this item. Items of class [`kSecClassGenericPassword`](ksecclassgenericpassword.md) have this attribute.
