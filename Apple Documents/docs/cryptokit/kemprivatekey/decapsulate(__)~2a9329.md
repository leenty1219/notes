---
title: "decapsulate(_:)"
path: /documentation/cryptokit/kemprivatekey/decapsulate(_:)
url: https://developer.apple.com/documentation/cryptokit/kemprivatekey/decapsulate(_:)
kind: method
module: Apple CryptoKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# decapsulate(_:)

*Instance Method*

Recovers a shared secret from an encapsulated representation.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
func decapsulate(_ encapsulated: Data) throws -> SymmetricKey
```

## Parameters

- `encapsulated`: The encapsulated shared secret that someone created using this key’s [`publicKey`](publickey-swift.property.md).

## Return Value

The decapsulated shared secret.
