---
title: "signature(for:context:)"
path: /documentation/cryptokit/mldsa65/privatekey/signature(for:context:)
url: https://developer.apple.com/documentation/cryptokit/mldsa65/privatekey/signature(for:context:)
kind: method
module: Apple CryptoKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# signature(for:context:)

*Instance Method*

Generates a MLDSA65 signature, with context.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
func signature<D, C>(for data: D, context: C) throws -> Data where D : DataProtocol, C : DataProtocol
```

## Parameters

- `data`: The data to sign.
- `context`: Context for the signature.

## Return Value

The MLDSA65 signature. This method throws if CryptoKit encounters an error producing the signature.

## See Also

### Signing data

- [`signature(for:)`](signature(for_)~63a1c0.md) — Generates a MLDSA65 signature.
