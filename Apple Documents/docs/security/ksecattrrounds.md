---
title: "kSecAttrRounds"
path: /documentation/security/ksecattrrounds
url: https://developer.apple.com/documentation/security/ksecattrrounds
kind: var
module: Security
platforms: "macOS 10.7+"
---

# kSecAttrRounds

*Global Variable*

A key whose value indicates the number of rounds to run the pseudorandom function.

**Availability:** macOS 10.7+

```swift
let kSecAttrRounds: CFString
```

## Discussion

The corresponding value is of type [`CFNumber`](../corefoundation/cfnumber.md) and indicates the number of rounds to run the pseudorandom function specified by [`kSecAttrPRF`](ksecattrprf.md) for a cryptographic key.
