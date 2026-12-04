---
title: "nonce"
path: /documentation/cryptokit/chachapoly/sealedbox/nonce
url: https://developer.apple.com/documentation/cryptokit/chachapoly/sealedbox/nonce
kind: property
module: Apple CryptoKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# nonce

*Instance Property*

The nonce used to encrypt the data.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
var nonce: ChaChaPoly.Nonce { get }
```

## See Also

### Inspecting the component elements

- [`ciphertext`](ciphertext.md) — The encrypted data.
- [`tag`](tag.md) — An authentication tag.
