---
title: "Curve25519.KeyAgreement.PrivateKey"
path: /documentation/cryptokit/curve25519/keyagreement/privatekey
url: https://developer.apple.com/documentation/cryptokit/curve25519/keyagreement/privatekey
kind: struct
module: Apple CryptoKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# Curve25519.KeyAgreement.PrivateKey

*Structure*

A Curve25519 private key used for key agreement.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
struct PrivateKey
```

## Topics

### Creating a private key

- [`init()`](privatekey/init().md) — Creates a random Curve25519 private key for key agreement.
- [`init(rawRepresentation:)`](privatekey/init(rawrepresentation_)~0b0b8d.md) — Creates a Curve25519 private key for key agreement from a collection of bytes.

### Reporting the private key

- [`rawRepresentation`](privatekey/rawrepresentation.md) — The raw representation of the key as a collection of contiguous bytes.

### Finding the public key

- [`publicKey`](privatekey/publickey.md) — The corresponding public key.

### Creating a shared secret

- [`sharedSecretFromKeyAgreement(with:)`](privatekey/sharedsecretfromkeyagreement(with_)~0cd7ae.md) — Computes a shared secret with the provided public key from another party.
- [`SharedSecret`](../../sharedsecret.md) — A key agreement result from which you can derive a symmetric cryptographic key.

## Relationships

### Conforms To

- [`Copyable`](../../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`DiffieHellmanKeyAgreement`](../../diffiehellmankeyagreement.md) — A Diffie-Hellman Key Agreement Key
- [`Escapable`](../../../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`HPKEDiffieHellmanPrivateKey`](../../hpkediffiehellmanprivatekey.md) — A type that represents the private key in a Diffie-Hellman key exchange.
- [`HPKEDiffieHellmanPrivateKeyGeneration`](../../hpkediffiehellmanprivatekeygeneration.md) — A type that represents the generation of private keys in a Diffie-Hellman key exchange.
- [`Sendable`](../../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Using keys

- [`Curve25519.KeyAgreement.PublicKey`](publickey.md) — A Curve25519 public key used for key agreement.
