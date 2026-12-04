---
title: "isValidSignature(_:for:)"
path: /documentation/cryptokit/p521/signing/publickey/isvalidsignature(_:for:)-5kwev
url: https://developer.apple.com/documentation/cryptokit/p521/signing/publickey/isvalidsignature(_:for:)-5kwev
kind: method
module: Apple CryptoKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# isValidSignature(_:for:)

*Instance Method*

Verifies an elliptic curve digital signature algorithm (ECDSA) signature on a block of data over the P-521 elliptic curve.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func isValidSignature<D>(_ signature: P521.Signing.ECDSASignature, for data: D) -> Bool where D : DataProtocol
```

## Parameters

- `signature`: The signature to verify.
- `data`: The signed data.

## Return Value

A Boolean value that’s `true` if the signature is valid for the given data; otherwise, `false`.

## See Also

### Verifying a signature

- [`isValidSignature(_:for:)`](isvalidsignature(__for_)-dhjh~1fd5fe.md) — Verifies an elliptic curve digital signature algorithm (ECDSA) signature on a digest over the P-521 elliptic curve.
- [`P521.Signing.ECDSASignature`](../ecdsasignature.md) — A P-521 elliptic curve digital signature algorithm (ECDSA) signature.
