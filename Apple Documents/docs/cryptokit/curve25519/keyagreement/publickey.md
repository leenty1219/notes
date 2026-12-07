---
title: "Curve25519.KeyAgreement.PublicKey"
path: /documentation/cryptokit/curve25519/keyagreement/publickey
url: https://developer.apple.com/documentation/cryptokit/curve25519/keyagreement/publickey
kind: struct
module: Apple CryptoKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# Curve25519.KeyAgreement.PublicKey

*Structure*

A Curve25519 public key used for key agreement.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
struct PublicKey
```

## Topics

### Creating a public key

- [`init(rawRepresentation:)`](publickey/init(rawrepresentation_)~0b0b8d.md) — Creates a Curve25519 public key for key agreement from a collection of bytes.

### Representing the key

- [`rawRepresentation`](publickey/rawrepresentation.md) — A representation of the Curve25519 public key as a collection of bytes.

### Type Aliases

- [`Curve25519.KeyAgreement.PublicKey.HPKEEphemeralPrivateKey`](publickey/hpkeephemeralprivatekey.md) — The type of the ephemeral private key associated with this public key.

### Default Implementations

- [HPKEDiffieHellmanPublicKey Implementations](publickey/hpkediffiehellmanpublickey-implementations.md)
- [HPKEPublicKeySerialization Implementations](publickey/hpkepublickeyserialization-implementations.md)

## Relationships

### Conforms To

- [`Copyable`](../../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Escapable`](../../../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`HPKEDiffieHellmanPublicKey`](../../hpkediffiehellmanpublickey.md) — A type that represents the public key in a Diffie-Hellman key exchange.
- [`HPKEPublicKeySerialization`](../../hpkepublickeyserialization.md) — A type that [`HPKE`](../../hpke.md) uses to encode the public key.
- [`Sendable`](../../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Using keys

- [`Curve25519.KeyAgreement.PrivateKey`](privatekey.md) — A Curve25519 private key used for key agreement.
