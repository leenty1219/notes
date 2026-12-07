---
title: "kSecCodeInfoDigestAlgorithms"
path: /documentation/security/kseccodeinfodigestalgorithms
url: https://developer.apple.com/documentation/security/kseccodeinfodigestalgorithms
kind: var
module: Security
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# kSecCodeInfoDigestAlgorithms

*Global Variable*

A key whose value is a list of the kinds of cryptographic hash functions available within the signature.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
let kSecCodeInfoDigestAlgorithms: CFString
```

## Discussion

The value is a [`CFArray`](../corefoundation/cfarray.md) of [`CFNumber`](../corefoundation/cfnumber.md) objects indicating the kinds of cryptographic hash functions available within the signature. The ordering of the items in the array has no significance in terms of priority, but determines the order in which the hashes appear in [`kSecCodeInfoCdHashes`](kseccodeinfocdhashes.md).
