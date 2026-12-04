---
title: "kSecCodeInfoCdHashes"
path: /documentation/security/kseccodeinfocdhashes
url: https://developer.apple.com/documentation/security/kseccodeinfocdhashes
kind: var
module: Security
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# kSecCodeInfoCdHashes

*Global Variable*

A key whose value is an array containing the unique binary identifier for every digest algorithm supported in the signature.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
let kSecCodeInfoCdHashes: CFString
```

## Discussion

The corresponding [`CFArray`](../corefoundation/cfarray.md) contains the values of the [`kSecCodeInfoUnique`](kseccodeinfounique.md) binary identifier for every digest algorithm supported in the signature in the same order as in the [`kSecCodeInfoDigestAlgorithms`](kseccodeinfodigestalgorithms.md) array. The [`kSecCodeInfoUnique`](kseccodeinfounique.md) value contained in this array corresponds to the [`kSecCodeInfoDigestAlgorithm`](kseccodeinfodigestalgorithm.md) value.
