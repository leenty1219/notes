---
title: "signature(for:)"
path: /documentation/cryptokit/p384/signing/privatekey/signature(for:)-8nncg
url: https://developer.apple.com/documentation/cryptokit/p384/signing/privatekey/signature(for:)-8nncg
kind: method
module: Apple CryptoKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# signature(for:)

*Instance Method*

Generates an Elliptic Curve Digital Signature Algorithm (ECDSA) signature of the data you provide over the P-384 elliptic curve, using SHA-384 as the hash function.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func signature<D>(for data: D) throws -> P384.Signing.ECDSASignature where D : DataProtocol
```

## Parameters

- `data`: The data to sign.

## Return Value

The signature corresponding to the data. The signing algorithm employs randomization to generate a different signature on every call, even for the same data and key.

## See Also

### Creating a signature

- [`signature(for:)`](signature(for_)-wrsj~00c4e5.md) — Generates an Elliptic Curve Digital Signature Algorithm (ECDSA) signature of the digest you provide over the P-384 elliptic curve.
- [`P384.Signing.ECDSASignature`](../ecdsasignature.md) — A P-384 elliptic curve digital signature algorithm (ECDSA) signature.
