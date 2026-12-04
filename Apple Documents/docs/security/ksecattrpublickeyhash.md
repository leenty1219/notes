---
title: "kSecAttrPublicKeyHash"
path: /documentation/security/ksecattrpublickeyhash
url: https://developer.apple.com/documentation/security/ksecattrpublickeyhash
kind: var
module: Security
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# kSecAttrPublicKeyHash

*Global Variable*

A key whose value indicates the item’s public key hash.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
let kSecAttrPublicKeyHash: CFString
```

## Discussion

The corresponding value is of type [`CFData`](../corefoundation/cfdata.md) and contains the hash of a certificate’s public key. Items of class [`kSecClassCertificate`](ksecclasscertificate.md) have this attribute. Read only.
