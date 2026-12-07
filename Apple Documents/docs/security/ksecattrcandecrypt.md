---
title: "kSecAttrCanDecrypt"
path: /documentation/security/ksecattrcandecrypt
url: https://developer.apple.com/documentation/security/ksecattrcandecrypt
kind: var
module: Security
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# kSecAttrCanDecrypt

*Global Variable*

A key whose value is a Boolean that indicates whether the cryptographic key can be used for decryption.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
let kSecAttrCanDecrypt: CFString
```

## Discussion

The corresponding value is of type [`CFBoolean`](../corefoundation/cfboolean.md) and indicates whether this cryptographic key can be used to decrypt data.

On key creation, if not explicitly specified, this attribute defaults to [`kCFBooleanTrue`](../corefoundation/kcfbooleantrue.md) for private keys and [`kCFBooleanFalse`](../corefoundation/kcfbooleanfalse.md) for public keys.
