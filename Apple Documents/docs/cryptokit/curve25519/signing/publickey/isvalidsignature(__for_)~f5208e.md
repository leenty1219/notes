---
title: "isValidSignature(_:for:)"
path: /documentation/cryptokit/curve25519/signing/publickey/isvalidsignature(_:for:)
url: https://developer.apple.com/documentation/cryptokit/curve25519/signing/publickey/isvalidsignature(_:for:)
kind: method
module: Apple CryptoKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# isValidSignature(_:for:)

*Instance Method*

Verifies an EdDSA signature over Curve25519.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func isValidSignature<S, D>(_ signature: S, for data: D) -> Bool where S : DataProtocol, D : DataProtocol
```

## Parameters

- `signature`: The signature to check against the given data.
- `data`: The data covered by the signature.

## Return Value

A Boolean value that’s `true` when the signature is valid for the given data.
