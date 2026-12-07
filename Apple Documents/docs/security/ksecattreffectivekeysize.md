---
title: "kSecAttrEffectiveKeySize"
path: /documentation/security/ksecattreffectivekeysize
url: https://developer.apple.com/documentation/security/ksecattreffectivekeysize
kind: var
module: Security
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# kSecAttrEffectiveKeySize

*Global Variable*

A key whose value indicates the effective number of bits in a cryptographic key.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
let kSecAttrEffectiveKeySize: CFString
```

## Discussion

The corresponding value is of type [`CFNumber`](../corefoundation/cfnumber.md) and indicates the effective number of bits in this cryptographic key. For example, a DES key has a [`kSecAttrKeySizeInBits`](ksecattrkeysizeinbits.md) of 64, but a [`kSecAttrEffectiveKeySize`](ksecattreffectivekeysize.md) of 56 bits.
