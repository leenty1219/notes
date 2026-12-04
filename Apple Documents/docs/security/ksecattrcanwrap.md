---
title: "kSecAttrCanWrap"
path: /documentation/security/ksecattrcanwrap
url: https://developer.apple.com/documentation/security/ksecattrcanwrap
kind: var
module: Security
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# kSecAttrCanWrap

*Global Variable*

A key whose value is a Boolean that indicates whether the cryptographic key can be used for wrapping.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
let kSecAttrCanWrap: CFString
```

## Discussion

The corresponding value is of type [`CFBoolean`](../corefoundation/cfboolean.md) and indicates whether this cryptographic key can be used to wrap another key.

On key creation, if not explicitly specified, this attribute defaults to [`kCFBooleanFalse`](../corefoundation/kcfbooleanfalse.md) for private keys and [`kCFBooleanTrue`](../corefoundation/kcfbooleantrue.md) for public keys.
