---
title: "kSecAttrAccount"
path: /documentation/security/ksecattraccount
url: https://developer.apple.com/documentation/security/ksecattraccount
kind: var
module: Security
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# kSecAttrAccount

*Global Variable*

A key whose value is a string indicating the item’s account name.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
let kSecAttrAccount: CFString
```

## Mentioned in

- [Searching for keychain items](searching-for-keychain-items.md)
- [Updating and deleting keychain items](updating-and-deleting-keychain-items.md)

## Discussion

The corresponding value is of type [`CFString`](../corefoundation/cfstring.md) and contains an account name. Items of class [`kSecClassGenericPassword`](ksecclassgenericpassword.md) and [`kSecClassInternetPassword`](ksecclassinternetpassword.md) have this attribute.
