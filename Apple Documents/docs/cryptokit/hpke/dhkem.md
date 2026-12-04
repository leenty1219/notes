---
title: "HPKE.DHKEM"
path: /documentation/cryptokit/hpke/dhkem
url: https://developer.apple.com/documentation/cryptokit/hpke/dhkem
kind: enum
module: Apple CryptoKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# HPKE.DHKEM

*Enumeration*

A container for Diffie-Hellman key encapsulation mechanisms (KEMs).

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
enum DHKEM
```

## Relationships

### Conforms To

- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Choosing cryptographic algorithms

- [`HPKE.Ciphersuite`](ciphersuite.md) — Cipher suites to use in hybrid public key encryption (HPKE).
- [`HPKE.AEAD`](aead.md) — The authenticated encryption with associated data (AEAD) algorithms to use in HPKE.
- [`HPKE.KDF`](kdf.md) — The key derivation functions to use in HPKE.
- [`HPKE.KEM`](kem.md) — The key encapsulation mechanisms to use in HPKE.
