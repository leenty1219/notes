---
title: "kSecAttrLabel"
path: /documentation/security/ksecattrlabel
url: https://developer.apple.com/documentation/security/ksecattrlabel
kind: var
module: Security
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# kSecAttrLabel

*Global Variable*

A key with a value that’s a string indicating the item’s label.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
let kSecAttrLabel: CFString
```

## Mentioned in

- [Adding a password to the keychain](adding-a-password-to-the-keychain.md)
- [Storing a Certificate in the Keychain](storing-a-certificate-in-the-keychain.md)

## Discussion

The corresponding value is of type [`CFString`](../corefoundation/cfstring.md) and contains the user-visible label for this item.

On key creation, if not explicitly specified, this attribute defaults to `NULL`.
