---
title: "kSecAttrKeySizeInBits"
path: /documentation/security/ksecattrkeysizeinbits
url: https://developer.apple.com/documentation/security/ksecattrkeysizeinbits
kind: var
module: Security
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# kSecAttrKeySizeInBits

*Global Variable*

A key whose value indicates the number of bits in a cryptographic key.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
let kSecAttrKeySizeInBits: CFString
```

## Mentioned in

- [Generating New Cryptographic Keys](generating-new-cryptographic-keys.md)

## Discussion

The corresponding value is of type [`CFNumber`](../corefoundation/cfnumber.md) and indicates the total number of bits in this cryptographic key.
