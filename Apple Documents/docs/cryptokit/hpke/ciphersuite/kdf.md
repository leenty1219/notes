---
title: "kdf"
path: /documentation/cryptokit/hpke/ciphersuite/kdf
url: https://developer.apple.com/documentation/cryptokit/hpke/ciphersuite/kdf
kind: property
module: Apple CryptoKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# kdf

*Instance Property*

The key derivation function (KDF) for deriving the symmetric key.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
let kdf: HPKE.KDF
```

## See Also

### Inspecting a cipher suite

- [`aead`](aead.md) — The authenticated encryption with additional data (AEAD) algorithm for encrypting and decrypting messages.
- [`kem`](kem.md) — The key encapsulation mechanism (KEM) for encapsulating the symmetric key.
