---
title: "init(nonce:ciphertext:tag:)"
path: /documentation/cryptokit/chachapoly/sealedbox/init(nonce:ciphertext:tag:)
url: https://developer.apple.com/documentation/cryptokit/chachapoly/sealedbox/init(nonce:ciphertext:tag:)
kind: init
module: Apple CryptoKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# init(nonce:ciphertext:tag:)

*Initializer*

Creates a sealed box from the given tag, nonce, and ciphertext.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
init<C, T>(nonce: ChaChaPoly.Nonce, ciphertext: C, tag: T) throws where C : DataProtocol, T : DataProtocol
```

## Parameters

- `nonce`: The nonce.
- `ciphertext`: The encrypted data.
- `tag`: An authentication tag.

## See Also

### Creating the sealed box

- [`init(combined:)`](init(combined_)~3d5a9f.md) — Creates a sealed box from the given data.
