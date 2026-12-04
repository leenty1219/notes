---
title: "HPKE.KDF"
path: /documentation/cryptokit/hpke/kdf
url: https://developer.apple.com/documentation/cryptokit/hpke/kdf
kind: enum
module: Apple CryptoKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# HPKE.KDF

*Enumeration*

The key derivation functions to use in HPKE.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
enum KDF
```

## Topics

### Enumeration Cases

- [`HPKE.KDF.HKDF_SHA256`](kdf/hkdf_sha256.md) — An HMAC-based key derivation function that uses SHA-2 hashing with a 256-bit digest.
- [`HPKE.KDF.HKDF_SHA384`](kdf/hkdf_sha384.md) — An HMAC-based key derivation function that uses SHA-2 hashing with a 384-bit digest.
- [`HPKE.KDF.HKDF_SHA512`](kdf/hkdf_sha512.md) — An HMAC-based key derivation function that uses SHA-2 hashing with a 512-bit digest.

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
- [`HPKE.AEAD`](aead.md) — The authenticated encryption with associated data (AEAD) algorithms to use in HPKE.
- [`HPKE.KEM`](kem.md) — The key encapsulation mechanisms to use in HPKE.
- [`HPKE.DHKEM`](dhkem.md) — A container for Diffie-Hellman key encapsulation mechanisms (KEMs).
