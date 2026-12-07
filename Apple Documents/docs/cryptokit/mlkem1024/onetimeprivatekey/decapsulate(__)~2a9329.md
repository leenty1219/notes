---
title: "decapsulate(_:)"
path: /documentation/cryptokit/mlkem1024/onetimeprivatekey/decapsulate(_:)
url: https://developer.apple.com/documentation/cryptokit/mlkem1024/onetimeprivatekey/decapsulate(_:)
kind: method
module: Apple CryptoKit
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# decapsulate(_:)

*Instance Method*

Decapsulate a shared secret.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
consuming func decapsulate<D>(_ encapsulated: D) throws -> SymmetricKey where D : DataProtocol
```

## Parameters

- `encapsulated`: An encapsulated shared secret, that you get by calling [`encapsulate()`](../publickey/encapsulate().md) on the corresponding public key.

## Return Value

The shared secret.
