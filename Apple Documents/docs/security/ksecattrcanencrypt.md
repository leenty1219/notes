---
title: "kSecAttrCanEncrypt"
path: /documentation/security/ksecattrcanencrypt
url: https://developer.apple.com/documentation/security/ksecattrcanencrypt
kind: var
module: Security
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# kSecAttrCanEncrypt

*Global Variable*

A key whose value is a Boolean that indicates whether the cryptographic key can be used for encryption.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
let kSecAttrCanEncrypt: CFString
```

## Mentioned in

- [Using Keys for Encryption](using-keys-for-encryption.md)

## Discussion

The corresponding value is of type [`CFBoolean`](../corefoundation/cfboolean.md) and indicates whether this cryptographic key can be used to encrypt data.

On key creation, if not explicitly specified, this attribute defaults to [`kCFBooleanFalse`](../corefoundation/kcfbooleanfalse.md) for private keys and [`kCFBooleanTrue`](../corefoundation/kcfbooleantrue.md) for public keys.
