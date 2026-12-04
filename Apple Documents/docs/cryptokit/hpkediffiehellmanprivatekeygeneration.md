---
title: "HPKEDiffieHellmanPrivateKeyGeneration"
path: /documentation/cryptokit/hpkediffiehellmanprivatekeygeneration
url: https://developer.apple.com/documentation/cryptokit/hpkediffiehellmanprivatekeygeneration
kind: protocol
module: Apple CryptoKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# HPKEDiffieHellmanPrivateKeyGeneration

*Protocol*

A type that represents the generation of private keys in a Diffie-Hellman key exchange.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
@preconcurrency protocol HPKEDiffieHellmanPrivateKeyGeneration : HPKEDiffieHellmanPrivateKey
```

## Topics

### Initializers

- [`init()`](hpkediffiehellmanprivatekeygeneration/init().md) — Creates a private key generator.

## Relationships

### Inherits From

- [`DiffieHellmanKeyAgreement`](diffiehellmankeyagreement.md) — A Diffie-Hellman Key Agreement Key
- [`HPKEDiffieHellmanPrivateKey`](hpkediffiehellmanprivatekey.md) — A type that represents the private key in a Diffie-Hellman key exchange.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

### Conforming Types

- [`Curve25519.KeyAgreement.PrivateKey`](curve25519/keyagreement/privatekey.md) — A Curve25519 private key used for key agreement.
- [`P256.KeyAgreement.PrivateKey`](p256/keyagreement/privatekey.md) — A P-256 private key used for key agreement.
- [`P384.KeyAgreement.PrivateKey`](p384/keyagreement/privatekey.md) — A P-384 private key used for key agreement.
- [`P521.KeyAgreement.PrivateKey`](p521/keyagreement/privatekey.md) — A P-521 private key used for key agreement.
