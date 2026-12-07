---
title: "init(data:)"
path: /documentation/cryptokit/aes/gcm/nonce/init(data:)
url: https://developer.apple.com/documentation/cryptokit/aes/gcm/nonce/init(data:)
kind: init
module: Apple CryptoKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# init(data:)

*Initializer*

Creates a nonce from the given data.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
init<D>(data: D) throws where D : DataProtocol
```

## Parameters

- `data`: A data representation of the nonce. The initializer throws an error if the data has a length smaller than 12 bytes.

## Discussion

Unless your use case calls for a nonce with a specific value, use the [`init()`](init().md) method to instead create a random nonce.

## See Also

### Creating a nonce

- [`init()`](init().md) — Creates a new random nonce.
