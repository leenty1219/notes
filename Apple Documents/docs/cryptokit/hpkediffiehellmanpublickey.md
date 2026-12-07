---
title: "HPKEDiffieHellmanPublicKey"
path: /documentation/cryptokit/hpkediffiehellmanpublickey
url: https://developer.apple.com/documentation/cryptokit/hpkediffiehellmanpublickey
kind: protocol
module: Apple CryptoKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# HPKEDiffieHellmanPublicKey

*Protocol*

A type that represents the public key in a Diffie-Hellman key exchange.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
@preconcurrency protocol HPKEDiffieHellmanPublicKey : HPKEPublicKeySerialization
```

## Topics

### Associated Types

- [`EphemeralPrivateKey`](hpkediffiehellmanpublickey/ephemeralprivatekey.md) — The type of the ephemeral private key.

## Relationships

### Inherits From

- [`HPKEPublicKeySerialization`](hpkepublickeyserialization.md) — A type that [`HPKE`](hpke.md) uses to encode the public key.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

### Conforming Types

- [`Curve25519.KeyAgreement.PublicKey`](curve25519/keyagreement/publickey.md) — A Curve25519 public key used for key agreement.
- [`P256.KeyAgreement.PublicKey`](p256/keyagreement/publickey.md) — A P-256 public key used for key agreement.
- [`P384.KeyAgreement.PublicKey`](p384/keyagreement/publickey.md) — A P-384 public key used for key agreement.
- [`P521.KeyAgreement.PublicKey`](p521/keyagreement/publickey.md) — A P-521 public key used for key agreement.
