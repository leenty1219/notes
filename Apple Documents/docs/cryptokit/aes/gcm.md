---
title: "AES.GCM"
path: /documentation/cryptokit/aes/gcm
url: https://developer.apple.com/documentation/cryptokit/aes/gcm
kind: enum
module: Apple CryptoKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# AES.GCM

*Enumeration*

The Advanced Encryption Standard (AES) Galois Counter Mode (GCM) cipher suite.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
enum GCM
```

## Topics

### Storing the output

- [`AES.GCM.SealedBox`](gcm/sealedbox.md) — A secure container for your data that you can access using a cipher.

### Getting a nonce

- [`AES.GCM.Nonce`](gcm/nonce.md) — A value used once during a cryptographic operation and then discarded.

### Securing the plaintext message

- [`seal(_:using:nonce:)`](gcm/seal(__using_nonce_)~46a1a3.md) — Secures the given plaintext message with encryption and an authentication tag.
- [`seal(_:using:nonce:authenticating:)`](gcm/seal(__using_nonce_authenticating_)~89cc12.md) — Secures the given plaintext message with encryption and an authentication tag that covers both the encrypted data and additional data.

### Decrypting and verifying the message

- [`open(_:using:)`](gcm/open(__using_)~687eb9.md) — Decrypts the message and verifies its authenticity.
- [`open(_:using:authenticating:)`](gcm/open(__using_authenticating_)~1400c5.md) — Decrypts the message and verifies the authenticity of both the encrypted message and additional data.

### Type Methods

- [`open(inPlace:using:nonce:authenticating:tag:)`](gcm/open(inplace_using_nonce_authenticating_tag_)~1a21de.md) — Decrypts the message and verifies its authenticity.
- [`seal(inPlace:using:nonce:authenticating:tag:)`](gcm/seal(inplace_using_nonce_authenticating_tag_)~644127.md) — Secures the given plaintext message with encryption and an optional authentication tag.

## Relationships

### Conforms To

- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
