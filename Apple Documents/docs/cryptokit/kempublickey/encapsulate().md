---
title: "encapsulate()"
path: /documentation/cryptokit/kempublickey/encapsulate()
url: https://developer.apple.com/documentation/cryptokit/kempublickey/encapsulate()
kind: method
module: Apple CryptoKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# encapsulate()

*Instance Method*

Generates and encapsulates a shared secret.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
func encapsulate() throws -> KEM.EncapsulationResult
```

## Return Value

The shared secret, and its encapsulated version.

## Discussion

Share the encapsulated secret with the person who has the [`KEMPrivateKey`](../kemprivatekey.md). They use [`decapsulate(_:)`](../kemprivatekey/decapsulate(__)~2a9329.md) to recover the shared secret.
