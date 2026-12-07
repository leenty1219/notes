---
title: "kSecAttrSynchronizableAny"
path: /documentation/security/ksecattrsynchronizableany
url: https://developer.apple.com/documentation/security/ksecattrsynchronizableany
kind: var
module: Security
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# kSecAttrSynchronizableAny

*Global Variable*

Specifies that both synchronizable and non-synchronizable results should be returned from a query.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
let kSecAttrSynchronizableAny: CFString
```

## Discussion

This may be used as a value for the [`kSecAttrSynchronizable`](ksecattrsynchronizable.md) dictionary key (in place of `kCFBooleanTrue` or `kCFBooleanFalse`) in a call to [`SecItemCopyMatching(_:_:)`](secitemcopymatching(____)~7979b8.md), [`SecItemUpdate(_:_:)`](secitemupdate(____)~31d8b0.md), or [`SecItemDelete(_:)`](secitemdelete(__)~05ebf8.md).
