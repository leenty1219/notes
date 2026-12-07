---
title: "signature(for:)"
path: /documentation/cryptokit/p521/signing/privatekey/signature(for:)-34g01
url: https://developer.apple.com/documentation/cryptokit/p521/signing/privatekey/signature(for:)-34g01
kind: method
module: Apple CryptoKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# signature(for:)

*Instance Method*

Generates an Elliptic Curve Digital Signature Algorithm (ECDSA) signature of the data you provide over the P-521 elliptic curve, using SHA-512 as the hash function.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func signature<D>(for data: D) throws -> P521.Signing.ECDSASignature where D : DataProtocol
```

## Parameters

- `data`: The data to sign.

## Return Value

The signature corresponding to the data. The signing algorithm employs randomization to generate a different signature on every call, even for the same data and key.

## See Also

### Creating a signature

- [`signature(for:)`](signature(for_)-7rxva~a6276d.md) — Generates an Elliptic Curve Digital Signature Algorithm (ECDSA) signature of the digest you provide over the P-521 elliptic curve.
- [`P521.Signing.ECDSASignature`](../ecdsasignature.md) — A P-521 elliptic curve digital signature algorithm (ECDSA) signature.
