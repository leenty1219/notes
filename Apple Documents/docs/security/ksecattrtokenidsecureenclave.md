---
title: "kSecAttrTokenIDSecureEnclave"
path: /documentation/security/ksecattrtokenidsecureenclave
url: https://developer.apple.com/documentation/security/ksecattrtokenidsecureenclave
kind: var
module: Security
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# kSecAttrTokenIDSecureEnclave

*Global Variable*

Specifies an item should be protected by the device’s Secure Enclave.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
let kSecAttrTokenIDSecureEnclave: CFString
```

## Mentioned in

- [Protecting keys with the Secure Enclave](protecting-keys-with-the-secure-enclave.md)

## Discussion

To generate a new key that’s protected by the Secure Enclave, call [`SecKeyGeneratePair(_:_:_:)`](seckeygeneratepair(______)~36e88d.md), setting the [`kSecAttrTokenID`](ksecattrtokenid.md) key in the parameters dictionary to [`kSecAttrTokenIDSecureEnclave`](ksecattrtokenidsecureenclave.md). For an example, see [Protecting keys with the Secure Enclave](protecting-keys-with-the-secure-enclave.md).
