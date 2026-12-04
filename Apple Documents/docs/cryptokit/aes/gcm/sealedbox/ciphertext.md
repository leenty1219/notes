---
title: "ciphertext"
path: /documentation/cryptokit/aes/gcm/sealedbox/ciphertext
url: https://developer.apple.com/documentation/cryptokit/aes/gcm/sealedbox/ciphertext
kind: property
module: Apple CryptoKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# ciphertext

*Instance Property*

The encrypted data.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
var ciphertext: Data { get }
```

## Discussion

The length of the ciphertext of a sealed box is the same as the length of the plaintext you encrypt.

## See Also

### Inspecting the component elements

- [`nonce`](nonce.md) — The nonce used to encrypt the data.
- [`tag`](tag.md) — An authentication tag.
