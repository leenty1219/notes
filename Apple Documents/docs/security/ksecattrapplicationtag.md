---
title: "kSecAttrApplicationTag"
path: /documentation/security/ksecattrapplicationtag
url: https://developer.apple.com/documentation/security/ksecattrapplicationtag
kind: var
module: Security
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# kSecAttrApplicationTag

*Global Variable*

A key whose value indicates the item’s private tag.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
let kSecAttrApplicationTag: CFString
```

## Mentioned in

- [Generating New Cryptographic Keys](generating-new-cryptographic-keys.md)

## Discussion

The corresponding value is of type [`CFData`](../corefoundation/cfdata.md) and contains private tag data.

On key creation, if not explicitly specified, this attribute defaults to `NULL`.
