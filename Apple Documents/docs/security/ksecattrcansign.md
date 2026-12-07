---
title: "kSecAttrCanSign"
path: /documentation/security/ksecattrcansign
url: https://developer.apple.com/documentation/security/ksecattrcansign
kind: var
module: Security
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# kSecAttrCanSign

*Global Variable*

A key whose value is a Boolean that indicates whether the cryptographic key can be used for digital signing.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
let kSecAttrCanSign: CFString
```

## Mentioned in

- [Signing and Verifying](signing-and-verifying.md)

## Discussion

The corresponding value is of type [`CFBoolean`](../corefoundation/cfboolean.md) and indicates whether this cryptographic key can be used to create a digital signature.

On key creation, if not explicitly specified, this attribute defaults to [`kCFBooleanTrue`](../corefoundation/kcfbooleantrue.md) for private keys and [`kCFBooleanFalse`](../corefoundation/kcfbooleanfalse.md) for public keys.
