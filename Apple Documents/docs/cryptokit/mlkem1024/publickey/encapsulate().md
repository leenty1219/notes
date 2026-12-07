---
title: "encapsulate()"
path: /documentation/cryptokit/mlkem1024/publickey/encapsulate()
url: https://developer.apple.com/documentation/cryptokit/mlkem1024/publickey/encapsulate()
kind: method
module: Apple CryptoKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# encapsulate()

*Instance Method*

Generates and encapsulates a shared secret.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
func encapsulate() throws -> KEM.EncapsulationResult
```

## Return Value

An encapsulated shared secret, that you decapsulate by calling [`decapsulate(_:)`](../privatekey/decapsulate(__)~2a9329.md) on the corresponding private key.
