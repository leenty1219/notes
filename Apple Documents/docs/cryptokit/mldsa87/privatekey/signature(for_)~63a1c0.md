---
title: "signature(for:)"
path: /documentation/cryptokit/mldsa87/privatekey/signature(for:)
url: https://developer.apple.com/documentation/cryptokit/mldsa87/privatekey/signature(for:)
kind: method
module: Apple CryptoKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# signature(for:)

*Instance Method*

Generates a MLDSA87 signature.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
func signature<D>(for data: D) throws -> Data where D : DataProtocol
```

## Parameters

- `data`: The data to sign.

## Return Value

The MLDSA87 signature. This method throws if CryptoKit encounters an error producing the signature.

## See Also

### Signing data

- [`signature(for:context:)`](signature(for_context_)~e1305c.md) — Generates a MLDSA87 signature, with context.
