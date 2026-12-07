---
title: "kSecAttrCanUnwrap"
path: /documentation/security/ksecattrcanunwrap
url: https://developer.apple.com/documentation/security/ksecattrcanunwrap
kind: var
module: Security
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# kSecAttrCanUnwrap

*Global Variable*

A key whose value is a Boolean that indicates whether the cryptographic key can be used for unwrapping.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
let kSecAttrCanUnwrap: CFString
```

## Discussion

The corresponding value is of type [`CFBoolean`](../corefoundation/cfboolean.md) and indicates whether this cryptographic key can be used to unwrap another key.

On key creation, if not explicitly specified, this attribute defaults to [`kCFBooleanTrue`](../corefoundation/kcfbooleantrue.md) for private keys and [`kCFBooleanFalse`](../corefoundation/kcfbooleanfalse.md) for public keys.
