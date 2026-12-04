---
title: "HPKE.AEAD"
path: /documentation/cryptokit/hpke/aead
url: https://developer.apple.com/documentation/cryptokit/hpke/aead
kind: enum
module: Apple CryptoKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# HPKE.AEAD

*Enumeration*

The authenticated encryption with associated data (AEAD) algorithms to use in HPKE.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
enum AEAD
```

## Topics

### Enumeration Cases

- [`HPKE.AEAD.AES_GCM_128`](aead/aes_gcm_128.md) — An Advanced Encryption Standard cipher in Galois/Counter Mode with a key length of 128 bits.
- [`HPKE.AEAD.AES_GCM_256`](aead/aes_gcm_256.md) — An Advanced Encryption Standard cipher in Galois/Counter Mode with a key length of 256 bits.
- [`HPKE.AEAD.chaChaPoly`](aead/chachapoly.md) — A ChaCha20 stream cipher with the Poly1305 message authentication code.
- [`HPKE.AEAD.exportOnly`](aead/exportonly.md) — An export-only mode.

## Relationships

### Conforms To

- [`CaseIterable`](../../swift/caseiterable.md) — A type that provides a collection of all of its values.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Choosing cryptographic algorithms

- [`HPKE.Ciphersuite`](ciphersuite.md) — Cipher suites to use in hybrid public key encryption (HPKE).
- [`HPKE.KDF`](kdf.md) — The key derivation functions to use in HPKE.
- [`HPKE.KEM`](kem.md) — The key encapsulation mechanisms to use in HPKE.
- [`HPKE.DHKEM`](dhkem.md) — A container for Diffie-Hellman key encapsulation mechanisms (KEMs).
