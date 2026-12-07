---
title: "MLKEM1024"
path: /documentation/cryptokit/mlkem1024
url: https://developer.apple.com/documentation/cryptokit/mlkem1024
kind: enum
module: Apple CryptoKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# MLKEM1024

*Enumeration*

The Module-Lattice key encapsulation mechanism (KEM).

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
enum MLKEM1024
```

## Topics

### Keys

- [`MLKEM1024.PrivateKey`](mlkem1024/privatekey.md) — A private key you use to decapsulate shared secrets with the Module-Lattice key encapsulation mechanism.
- [`MLKEM1024.PublicKey`](mlkem1024/publickey.md) — A public key you use to encapsulate shared secrets with the Module-Lattice key encapsulation mechanism.

### Structures

- [`MLKEM1024.OneTimePrivateKey`](mlkem1024/onetimeprivatekey.md)

## Relationships

### Conforms To

- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Key encapsulation mechanisms (KEM)

- [`KEM`](kem.md) — A key encapsulation mechanism.
- [`MLKEM768`](mlkem768.md) — The Module-Lattice key encapsulation mechanism (KEM).
- [`XWingMLKEM768X25519`](xwingmlkem768x25519.md) — The X-Wing (ML-KEM768 with X25519) Key Encapsulation Mechanism, defined in https://datatracker.ietf.org/doc/html/draft-connolly-cfrg-xwing-kem-06
