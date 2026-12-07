---
title: "kSecAttrSalt"
path: /documentation/security/ksecattrsalt
url: https://developer.apple.com/documentation/security/ksecattrsalt
kind: var
module: Security
platforms: "macOS 10.7+"
---

# kSecAttrSalt

*Global Variable*

A key whose value indicates the salt to use for this item.

**Availability:** macOS 10.7+

```swift
let kSecAttrSalt: CFString
```

## Discussion

The corresponding value is of type [`CFData`](../corefoundation/cfdata.md) that indicates the salt to use with this cryptographic key.
