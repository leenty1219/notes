---
title: "signature(for:)"
path: /documentation/cryptokit/p256/signing/privatekey/signature(for:)-1iyzc
url: https://developer.apple.com/documentation/cryptokit/p256/signing/privatekey/signature(for:)-1iyzc
kind: method
module: Apple CryptoKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# signature(for:)

*Instance Method*

Generates an Elliptic Curve Digital Signature Algorithm (ECDSA) signature of the digest you provide over the P-256 elliptic curve.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func signature<D>(for digest: D) throws -> P256.Signing.ECDSASignature where D : Digest
```

## Parameters

- `digest`: The digest of the data to sign.

## Return Value

The signature corresponding to the digest. The signing algorithm employs randomization to generate a different signature on every call, even for the same data and key.

## See Also

### Creating a signature

- [`signature(for:)`](signature(for_)-5h94p~2a47da.md) — Generates an Elliptic Curve Digital Signature Algorithm (ECDSA) signature of the data you provide over the P-256 elliptic curve, using SHA-256 as the hash function.
- [`P256.Signing.ECDSASignature`](../ecdsasignature.md) — A P-256 elliptic curve digital signature algorithm (ECDSA) signature.
