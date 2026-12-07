---
title: "HPKEPublicKeySerialization"
path: /documentation/cryptokit/hpkepublickeyserialization
url: https://developer.apple.com/documentation/cryptokit/hpkepublickeyserialization
kind: protocol
module: Apple CryptoKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# HPKEPublicKeySerialization

*Protocol*

A type that [`HPKE`](hpke.md) uses to encode the public key.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
@preconcurrency protocol HPKEPublicKeySerialization : Sendable
```

## Topics

### Initializers

- [`init(_:kem:)`](hpkepublickeyserialization/init(__kem_)~a6c57f.md) — Creates a public key from an encoded representation.

### Instance Methods

- [`hpkeRepresentation(kem:)`](hpkepublickeyserialization/hpkerepresentation(kem_)~0656fa.md) — Creates an encoded representation of the public key.

## Relationships

### Inherits From

- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

### Inherited By

- [`HPKEDiffieHellmanPublicKey`](hpkediffiehellmanpublickey.md) — A type that represents the public key in a Diffie-Hellman key exchange.
- [`HPKEKEMPublicKey`](hpkekempublickey.md) — A type that represents the public key in HPKE

### Conforming Types

- [`Curve25519.KeyAgreement.PublicKey`](curve25519/keyagreement/publickey.md) — A Curve25519 public key used for key agreement.
- [`P256.KeyAgreement.PublicKey`](p256/keyagreement/publickey.md) — A P-256 public key used for key agreement.
- [`P384.KeyAgreement.PublicKey`](p384/keyagreement/publickey.md) — A P-384 public key used for key agreement.
- [`P521.KeyAgreement.PublicKey`](p521/keyagreement/publickey.md) — A P-521 public key used for key agreement.
- [`XWingMLKEM768X25519.PublicKey`](xwingmlkem768x25519/publickey.md)
