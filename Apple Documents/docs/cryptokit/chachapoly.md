---
title: "ChaChaPoly"
path: /documentation/cryptokit/chachapoly
url: https://developer.apple.com/documentation/cryptokit/chachapoly
kind: enum
module: Apple CryptoKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# ChaChaPoly

*Enumeration*

An implementation of the ChaCha20-Poly1305 cipher.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
enum ChaChaPoly
```

## Topics

### Storing the output

- [`ChaChaPoly.SealedBox`](chachapoly/sealedbox.md) — A secure container for your data that you access using a cipher.

### Getting a nonce

- [`ChaChaPoly.Nonce`](chachapoly/nonce.md) — A value used once during a cryptographic operation and then discarded.

### Securing the plaintext message

- [`seal(_:using:nonce:)`](chachapoly/seal(__using_nonce_)~46a1a3.md) — Secures the given plaintext message with encryption and an authentication tag.
- [`seal(_:using:nonce:authenticating:)`](chachapoly/seal(__using_nonce_authenticating_)~89cc12.md) — Secures the given plaintext message with encryption and an authentication tag that covers both the encrypted data and additional data.

### Decrypting and verifying the message

- [`open(_:using:)`](chachapoly/open(__using_)~687eb9.md) — Decrypts the message and verifies its authenticity.
- [`open(_:using:authenticating:)`](chachapoly/open(__using_authenticating_)~1400c5.md) — Decrypts the message and verifies the authenticity of both the encrypted message and additional data.

### Type Methods

- [`open(inPlace:using:nonce:authenticating:tag:)`](chachapoly/open(inplace_using_nonce_authenticating_tag_)~1a21de.md) — Decrypts the message and verifies the authenticity of both the encrypted message and additional data.
- [`seal(inPlace:using:nonce:authenticating:tag:)`](chachapoly/seal(inplace_using_nonce_authenticating_tag_)~644127.md) — Secures the given plaintext message in place with encryption and an authentication tag.

## Relationships

### Conforms To

- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Ciphers

- [`AES`](aes.md) — A container for Advanced Encryption Standard (AES) ciphers.
