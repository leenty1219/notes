---
title: "P521.KeyAgreement.PublicKey"
path: /documentation/cryptokit/p521/keyagreement/publickey
url: https://developer.apple.com/documentation/cryptokit/p521/keyagreement/publickey
kind: struct
module: Apple CryptoKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# P521.KeyAgreement.PublicKey

*Structure*

A P-521 public key used for key agreement.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
struct PublicKey
```

## Topics

### Creating a public key

- [`init(rawRepresentation:)`](publickey/init(rawrepresentation_)~0b0b8d.md) — Creates a P-521 public key for key agreement from a collection of bytes.
- [`init(compactRepresentation:)`](publickey/init(compactrepresentation_)~2ed3c6.md) — Creates a P-521 public key for key agreement from a compact representation of the key.
- [`init(derRepresentation:)`](publickey/init(derrepresentation_)~95255a.md) — Creates a P-521 public key for key agreement from a Distinguished Encoding Rules (DER) encoded representation.
- [`init(pemRepresentation:)`](publickey/init(pemrepresentation_)~70c0d2.md) — Creates a P-521 public key for key agreement from a Privacy-Enhanced Mail (PEM) representation.
- [`init(x963Representation:)`](publickey/init(x963representation_)~5b74aa.md) — Creates a P-521 public key for key agreement from an ANSI x9.63 representation.
- [`init(compressedRepresentation:)`](publickey/init(compressedrepresentation_)~3c9d88.md) — Creates a P-521 public key for key agreement from a compressed representation of the key.

### Representing the key

- [`rawRepresentation`](publickey/rawrepresentation.md) — A full representation of the public key.
- [`compactRepresentation`](publickey/compactrepresentation.md) — A compact representation of the public key.
- [`derRepresentation`](publickey/derrepresentation.md) — A Distinguished Encoding Rules (DER) encoded representation of the public key.
- [`pemRepresentation`](publickey/pemrepresentation.md) — A Privacy-Enhanced Mail (PEM) representation of the public key.
- [`x963Representation`](publickey/x963representation.md) — An ANSI x9.63 representation of the public key.
- [`compressedRepresentation`](publickey/compressedrepresentation.md) — A compressed representation of the public key.

### Type Aliases

- [`P521.KeyAgreement.PublicKey.HPKEEphemeralPrivateKey`](publickey/hpkeephemeralprivatekey.md) — The type of the ephemeral private key associated with this public key.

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

- [`P521.KeyAgreement.PrivateKey`](privatekey.md) — A P-521 private key used for key agreement.
