---
title: "kSecAttrPRF"
path: /documentation/security/ksecattrprf
url: https://developer.apple.com/documentation/security/ksecattrprf
kind: var
module: Security
platforms: "macOS 10.7+"
---

# kSecAttrPRF

*Global Variable*

A key whose value indicates the item’s pseudorandom function.

**Availability:** macOS 10.7+

```swift
let kSecAttrPRF: CFString
```

## Discussion

The corresponding value is of type [`CFString`](../corefoundation/cfstring.md) and indicates the pseudorandom function associated with this cryptographic key. See [Pseudorandom Function Values](item-attribute-keys-and-values.md#Pseudorandom-Function-Values) for a list of valid values.
