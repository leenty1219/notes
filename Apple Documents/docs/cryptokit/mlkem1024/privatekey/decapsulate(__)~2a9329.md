---
title: "decapsulate(_:)"
path: /documentation/cryptokit/mlkem1024/privatekey/decapsulate(_:)
url: https://developer.apple.com/documentation/cryptokit/mlkem1024/privatekey/decapsulate(_:)
kind: method
module: Apple CryptoKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# decapsulate(_:)

*Instance Method*

Decapsulate a shared secret.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
func decapsulate<D>(_ encapsulated: D) throws -> SymmetricKey where D : DataProtocol
```

## Parameters

- `encapsulated`: An encapsulated shared secret, that you get by calling [`encapsulate()`](../publickey/encapsulate().md) on the corresponding public key.

## Return Value

The shared secret.
