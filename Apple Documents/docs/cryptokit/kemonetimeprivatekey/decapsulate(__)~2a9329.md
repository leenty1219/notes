---
title: "decapsulate(_:)"
path: /documentation/cryptokit/kemonetimeprivatekey/decapsulate(_:)
url: https://developer.apple.com/documentation/cryptokit/kemonetimeprivatekey/decapsulate(_:)
kind: method
module: Apple CryptoKit
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# decapsulate(_:)

*Instance Method*

Recovers a shared secret from an encapsulated representation.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
consuming func decapsulate(_ encapsulated: Data) throws -> SymmetricKey
```

## Parameters

- `encapsulated`: The encapsulated shared secret that someone created using this key’s [`publicKey`](publickey-swift.property.md).

## Return Value

The decapsulated shared secret.
