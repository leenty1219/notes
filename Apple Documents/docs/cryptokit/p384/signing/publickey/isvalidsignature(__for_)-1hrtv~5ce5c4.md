---
title: "isValidSignature(_:for:)"
path: /documentation/cryptokit/p384/signing/publickey/isvalidsignature(_:for:)-1hrtv
url: https://developer.apple.com/documentation/cryptokit/p384/signing/publickey/isvalidsignature(_:for:)-1hrtv
kind: method
module: Apple CryptoKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# isValidSignature(_:for:)

*Instance Method*

Verifies an elliptic curve digital signature algorithm (ECDSA) signature on a digest over the P-384 elliptic curve.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func isValidSignature<D>(_ signature: P384.Signing.ECDSASignature, for digest: D) -> Bool where D : Digest
```

## Parameters

- `signature`: The signature to verify.
- `digest`: The signed digest.

## Return Value

A Boolean value that’s `true` if the signature is valid for the given digest; otherwise, `false`.

## See Also

### Verifying a signature

- [`isValidSignature(_:for:)`](isvalidsignature(__for_)-2zf75~250868.md) — Verifies an elliptic curve digital signature algorithm (ECDSA) signature on a block of data over the P-384 elliptic curve.
- [`P384.Signing.ECDSASignature`](../ecdsasignature.md) — A P-384 elliptic curve digital signature algorithm (ECDSA) signature.
