---
title: "kSecAttrPath"
path: /documentation/security/ksecattrpath
url: https://developer.apple.com/documentation/security/ksecattrpath
kind: var
module: Security
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# kSecAttrPath

*Global Variable*

A key whose value is a string indicating the item’s path attribute.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
let kSecAttrPath: CFString
```

## Discussion

The corresponding value is of type [`CFString`](../corefoundation/cfstring.md) and represents a path, typically the path component of the URL. Items of class [`kSecClassInternetPassword`](ksecclassinternetpassword.md) have this attribute.
