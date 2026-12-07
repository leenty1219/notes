---
title: "isValidSignature(_:for:)"
path: /documentation/cryptokit/mldsa87/publickey/isvalidsignature(_:for:)
url: https://developer.apple.com/documentation/cryptokit/mldsa87/publickey/isvalidsignature(_:for:)
kind: method
module: Apple CryptoKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# isValidSignature(_:for:)

*Instance Method*

Verifies a MLDSA87 signature.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
func isValidSignature<S, D>(_ signature: S, for data: D) -> Bool where S : DataProtocol, D : DataProtocol
```

## Parameters

- `signature`: The MLDSA87 signature to verify.
- `data`: The signed data.

## Return Value

`true` if the signature is valid, `false` otherwise.
