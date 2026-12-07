---
title: "seedRepresentation"
path: /documentation/cryptokit/mlkem1024/privatekey/seedrepresentation
url: https://developer.apple.com/documentation/cryptokit/mlkem1024/privatekey/seedrepresentation
kind: property
module: Apple CryptoKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# seedRepresentation

*Instance Property*

The private key’s seed representation.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
var seedRepresentation: Data { get }
```

## Discussion

The seed is `d||z`, as specified in the algorithm `ML-KEM.KeyGen_internal(d,z)` (Algorithm 16) of FIPS 203.

## See Also

### Inspecting a private key’s properties

- [`integrityCheckedRepresentation`](integritycheckedrepresentation.md) — An integrity-checked representation of the private key.
- [`publicKey`](publickey.md) — The corresponding public key.
