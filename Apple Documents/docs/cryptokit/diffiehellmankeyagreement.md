---
title: "DiffieHellmanKeyAgreement"
path: /documentation/cryptokit/diffiehellmankeyagreement
url: https://developer.apple.com/documentation/cryptokit/diffiehellmankeyagreement
kind: protocol
module: Apple CryptoKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# DiffieHellmanKeyAgreement

*Protocol*

A Diffie-Hellman Key Agreement Key

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
@preconcurrency protocol DiffieHellmanKeyAgreement : Sendable
```

## Topics

### Associated Types

- [`PublicKey`](diffiehellmankeyagreement/publickey-swift.associatedtype.md) — The public key share type to perform the DH Key Agreement

### Instance Properties

- [`publicKey`](diffiehellmankeyagreement/publickey-swift.property.md)

### Instance Methods

- [`sharedSecretFromKeyAgreement(with:)`](diffiehellmankeyagreement/sharedsecretfromkeyagreement(with_)~0cd7ae.md) — Performs a Diffie-Hellman Key Agreement.

## Relationships

### Inherits From

- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

### Inherited By

- [`HPKEDiffieHellmanPrivateKey`](hpkediffiehellmanprivatekey.md) — A type that represents the private key in a Diffie-Hellman key exchange.
- [`HPKEDiffieHellmanPrivateKeyGeneration`](hpkediffiehellmanprivatekeygeneration.md) — A type that represents the generation of private keys in a Diffie-Hellman key exchange.

### Conforming Types

- [`Curve25519.KeyAgreement.PrivateKey`](curve25519/keyagreement/privatekey.md) — A Curve25519 private key used for key agreement.
- [`P256.KeyAgreement.PrivateKey`](p256/keyagreement/privatekey.md) — A P-256 private key used for key agreement.
- [`P384.KeyAgreement.PrivateKey`](p384/keyagreement/privatekey.md) — A P-384 private key used for key agreement.
- [`P521.KeyAgreement.PrivateKey`](p521/keyagreement/privatekey.md) — A P-521 private key used for key agreement.
- [`SecureEnclave.P256.KeyAgreement.PrivateKey`](secureenclave/p256/keyagreement/privatekey.md) — A P-256 private key used for key agreement.
