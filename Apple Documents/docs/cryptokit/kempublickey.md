---
title: "KEMPublicKey"
path: /documentation/cryptokit/kempublickey
url: https://developer.apple.com/documentation/cryptokit/kempublickey
kind: protocol
module: Apple CryptoKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# KEMPublicKey

*Protocol*

The public key for a key encapsulation mechanism.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
@preconcurrency protocol KEMPublicKey : Sendable
```

## Topics

### Instance Methods

- [`encapsulate()`](kempublickey/encapsulate().md) — Generates and encapsulates a shared secret.

## Relationships

### Inherits From

- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

### Inherited By

- [`HPKEKEMPublicKey`](hpkekempublickey.md) — A type that represents the public key in HPKE

### Conforming Types

- [`MLKEM1024.PublicKey`](mlkem1024/publickey.md) — A public key you use to encapsulate shared secrets with the Module-Lattice key encapsulation mechanism.
- [`MLKEM768.PublicKey`](mlkem768/publickey.md) — A public key you use to encapsulate shared secrets with the Module-Lattice key encapsulation mechanism.
- [`XWingMLKEM768X25519.PublicKey`](xwingmlkem768x25519/publickey.md)

## See Also

### KEM keys

- [`KEMPrivateKey`](kemprivatekey.md) — The private key for a key encapsulation mechanism.
