---
title: "HPKEKEMPublicKey"
path: /documentation/cryptokit/hpkekempublickey
url: https://developer.apple.com/documentation/cryptokit/hpkekempublickey
kind: protocol
module: Apple CryptoKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# HPKEKEMPublicKey

*Protocol*

A type that represents the public key in HPKE

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
@preconcurrency protocol HPKEKEMPublicKey : HPKEPublicKeySerialization, KEMPublicKey
```

## Topics

### Associated Types

- [`EphemeralPrivateKey`](hpkekempublickey/ephemeralprivatekey.md) — The type of the ephemeral private key.

## Relationships

### Inherits From

- [`HPKEPublicKeySerialization`](hpkepublickeyserialization.md) — A type that [`HPKE`](hpke.md) uses to encode the public key.
- [`KEMPublicKey`](kempublickey.md) — The public key for a key encapsulation mechanism.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

### Conforming Types

- [`XWingMLKEM768X25519.PublicKey`](xwingmlkem768x25519/publickey.md)
