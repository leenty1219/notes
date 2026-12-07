---
title: "kSecAttrServer"
path: /documentation/security/ksecattrserver
url: https://developer.apple.com/documentation/security/ksecattrserver
kind: var
module: Security
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# kSecAttrServer

*Global Variable*

A key whose value is a string indicating the item’s server.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
let kSecAttrServer: CFString
```

## Mentioned in

- [Adding a password to the keychain](adding-a-password-to-the-keychain.md)

## Discussion

The corresponding value is of type [`CFString`](../corefoundation/cfstring.md) and contains the server’s domain name or IP address. Items of class [`kSecClassInternetPassword`](ksecclassinternetpassword.md) have this attribute.
