---
title: "kSecAttrKeyType"
path: /documentation/security/ksecattrkeytype
url: https://developer.apple.com/documentation/security/ksecattrkeytype
kind: var
module: Security
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# kSecAttrKeyType

*Global Variable*

A key whose value indicates the item’s algorithm.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
let kSecAttrKeyType: CFString
```

## Mentioned in

- [Generating New Cryptographic Keys](generating-new-cryptographic-keys.md)

## Discussion

The corresponding value is of type [`CFNumber`](../corefoundation/cfnumber.md) and indicates the algorithm associated with this cryptographic key. See [Key Type Values](item-attribute-keys-and-values.md#Key-Type-Values) for a list of valid values.
