---
title: "XWingMLKEM768X25519"
path: /documentation/cryptokit/xwingmlkem768x25519
url: https://developer.apple.com/documentation/cryptokit/xwingmlkem768x25519
kind: enum
module: Apple CryptoKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# XWingMLKEM768X25519

*Enumeration*

The X-Wing (ML-KEM768 with X25519) Key Encapsulation Mechanism, defined in https://datatracker.ietf.org/doc/html/draft-connolly-cfrg-xwing-kem-06

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
enum XWingMLKEM768X25519
```

## Topics

### Keys

- [`XWingMLKEM768X25519.PrivateKey`](xwingmlkem768x25519/privatekey.md)
- [`XWingMLKEM768X25519.PublicKey`](xwingmlkem768x25519/publickey.md)

### Structures

- [`XWingMLKEM768X25519.OneTimePrivateKey`](xwingmlkem768x25519/onetimeprivatekey.md)

## Relationships

### Conforms To

- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Key encapsulation mechanisms (KEM)

- [`KEM`](kem.md) — A key encapsulation mechanism.
- [`MLKEM768`](mlkem768.md) — The Module-Lattice key encapsulation mechanism (KEM).
- [`MLKEM1024`](mlkem1024.md) — The Module-Lattice key encapsulation mechanism (KEM).
