---
title: "init(copying:)"
path: /documentation/cryptokit/aes/gcm/nonce/init(copying:)
url: https://developer.apple.com/documentation/cryptokit/aes/gcm/nonce/init(copying:)
kind: init
module: Apple CryptoKit
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# init(copying:)

*Initializer*

Creates a nonce from the given data.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
init(copying bytes: RawSpan) throws
```

## Parameters

- `bytes`: The bytes that represent the nonce. The initializer throws an error if the data has a length smaller than 12 bytes.

## Discussion

Unless your use case calls for a nonce with a specific value, use the [`init()`](init().md) method to instead create a random nonce.
