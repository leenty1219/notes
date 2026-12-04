---
title: "combined"
path: /documentation/cryptokit/aes/gcm/sealedbox/combined
url: https://developer.apple.com/documentation/cryptokit/aes/gcm/sealedbox/combined
kind: property
module: Apple CryptoKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# combined

*Instance Property*

A combined element composed of the nonce, encrypted data, and authentication tag.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
var combined: Data? { get }
```

## Discussion

The combined representation is only available when the [`AES.GCM.Nonce`](../nonce.md) size is the default size of 12 bytes. The data layout of the combined representation is nonce, ciphertext, then tag.
