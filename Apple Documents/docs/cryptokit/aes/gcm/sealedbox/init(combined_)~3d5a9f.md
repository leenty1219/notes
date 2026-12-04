---
title: "init(combined:)"
path: /documentation/cryptokit/aes/gcm/sealedbox/init(combined:)
url: https://developer.apple.com/documentation/cryptokit/aes/gcm/sealedbox/init(combined:)
kind: init
module: Apple CryptoKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# init(combined:)

*Initializer*

Creates a sealed box from the combined bytes of an authentication tag, nonce, and encrypted data.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
init<D>(combined: D) throws where D : DataProtocol
```

## Parameters

- `combined`: The combined bytes of the nonce, encrypted data, and authentication tag.

## See Also

### Creating the sealed box

- [`init(nonce:ciphertext:tag:)`](init(nonce_ciphertext_tag_)~f53096.md) — Creates a sealed box from the given tag, nonce, and ciphertext.
