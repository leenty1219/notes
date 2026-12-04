---
title: "tag"
path: /documentation/cryptokit/chachapoly/sealedbox/tag
url: https://developer.apple.com/documentation/cryptokit/chachapoly/sealedbox/tag
kind: property
module: Apple CryptoKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# tag

*Instance Property*

An authentication tag.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
var tag: Data { get }
```

## Discussion

The authentication tag has a length of 16 bytes.

## See Also

### Inspecting the component elements

- [`nonce`](nonce.md) — The nonce used to encrypt the data.
- [`ciphertext`](ciphertext.md) — The encrypted data.
