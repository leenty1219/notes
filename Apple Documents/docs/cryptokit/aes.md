---
title: "AES"
path: /documentation/cryptokit/aes
url: https://developer.apple.com/documentation/cryptokit/aes
kind: enum
module: Apple CryptoKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# AES

*Enumeration*

A container for Advanced Encryption Standard (AES) ciphers.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
enum AES
```

## Topics

### AES modes

- [`AES.GCM`](aes/gcm.md) — The Advanced Encryption Standard (AES) Galois Counter Mode (GCM) cipher suite.

### AES wrappers

- [`AES.KeyWrap`](aes/keywrap.md) — An implementation of AES Key Wrapping in accordance with the IETF RFC 3394 specification.

## Relationships

### Conforms To

- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Ciphers

- [`ChaChaPoly`](chachapoly.md) — An implementation of the ChaCha20-Poly1305 cipher.
