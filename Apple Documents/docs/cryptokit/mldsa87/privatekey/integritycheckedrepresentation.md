---
title: "integrityCheckedRepresentation"
path: /documentation/cryptokit/mldsa87/privatekey/integritycheckedrepresentation
url: https://developer.apple.com/documentation/cryptokit/mldsa87/privatekey/integritycheckedrepresentation
kind: property
module: Apple CryptoKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# integrityCheckedRepresentation

*Instance Property*

The integrity-checked data representation of the private key.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
var integrityCheckedRepresentation: Data { get }
```

## Discussion

This representation is 64 bytes long, and contains the seed and a hash of the public key.

## See Also

### Inspecting a private key’s properties

- [`publicKey`](publickey.md) — The associated public key.
- [`seedRepresentation`](seedrepresentation.md) — The seed representation of the private key.
