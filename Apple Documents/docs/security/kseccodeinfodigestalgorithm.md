---
title: "kSecCodeInfoDigestAlgorithm"
path: /documentation/security/kseccodeinfodigestalgorithm
url: https://developer.apple.com/documentation/security/kseccodeinfodigestalgorithm
kind: var
module: Security
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# kSecCodeInfoDigestAlgorithm

*Global Variable*

A key whose value is a number indicating the cryptographic hash function.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
let kSecCodeInfoDigestAlgorithm: CFString
```

## Discussion

The value is a [`CFNumber`](../corefoundation/cfnumber.md) indicating the kind of cryptographic hash function used within the signature to seal its pieces together. See [`SecCSDigestAlgorithm`](seccsdigestalgorithm.md) for possible value.
