---
title: "signature(for:)"
path: /documentation/cryptokit/secureenclave/mldsa65/privatekey/signature(for:)
url: https://developer.apple.com/documentation/cryptokit/secureenclave/mldsa65/privatekey/signature(for:)
kind: method
module: Apple CryptoKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# signature(for:)

*Instance Method*

Generates a MLDSA65 signature

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
func signature<D>(for data: D) throws -> Data where D : DataProtocol
```

## Parameters

- `data`: The data to sign

## Return Value

The MLDSA65 signature

## Discussion

> **Throws**
>
> If there is a failure producing the signature
