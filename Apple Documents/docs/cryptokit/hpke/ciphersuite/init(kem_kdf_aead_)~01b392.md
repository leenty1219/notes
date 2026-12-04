---
title: "init(kem:kdf:aead:)"
path: /documentation/cryptokit/hpke/ciphersuite/init(kem:kdf:aead:)
url: https://developer.apple.com/documentation/cryptokit/hpke/ciphersuite/init(kem:kdf:aead:)
kind: init
module: Apple CryptoKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# init(kem:kdf:aead:)

*Initializer*

Creates an HPKE cipher suite.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
init(kem: HPKE.KEM, kdf: HPKE.KDF, aead: HPKE.AEAD)
```

## Parameters

- `kem`: The key encapsulation mechanism for encapsulating the symmetric key.
- `kdf`: The key derivation function for deriving the symmetric key.
- `aead`: The authenticated encryption with additional data (AEAD) algorithm for encrypting and decrypting messages.
