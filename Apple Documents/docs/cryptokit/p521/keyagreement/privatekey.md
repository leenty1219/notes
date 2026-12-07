---
title: "P521.KeyAgreement.PrivateKey"
path: /documentation/cryptokit/p521/keyagreement/privatekey
url: https://developer.apple.com/documentation/cryptokit/p521/keyagreement/privatekey
kind: struct
module: Apple CryptoKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# P521.KeyAgreement.PrivateKey

*Structure*

A P-521 private key used for key agreement.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
struct PrivateKey
```

## Topics

### Creating a private key

- [`init(compactRepresentable:)`](privatekey/init(compactrepresentable_)~930ecc.md) — Creates a random P-521 private key for key agreement.
- [`init(rawRepresentation:)`](privatekey/init(rawrepresentation_)~0b0b8d.md) — Creates a P-521 private key for key agreement from a collection of bytes.
- [`init(derRepresentation:)`](privatekey/init(derrepresentation_)~95255a.md) — Creates a P-521 private key for key agreement from a Distinguished Encoding Rules (DER) encoded representation.
- [`init(pemRepresentation:)`](privatekey/init(pemrepresentation_)~70c0d2.md) — Creates a P-521 private key for key agreement from a Privacy-Enhanced Mail PEM) representation.
- [`init(x963Representation:)`](privatekey/init(x963representation_)~5b74aa.md) — Creates a P-521 private key for key agreement from an ANSI x9.63 representation.

### Representing the key

- [`rawRepresentation`](privatekey/rawrepresentation.md) — A data representation of the private key.
- [`derRepresentation`](privatekey/derrepresentation.md) — A Distinguished Encoding Rules (DER) encoded representation of the private key.
- [`pemRepresentation`](privatekey/pemrepresentation.md) — A Privacy-Enhanced Mail (PEM) representation of the private key.
- [`x963Representation`](privatekey/x963representation.md) — An ANSI x9.63 representation of the private key.

### Finding the public key

- [`publicKey`](privatekey/publickey.md) — The corresponding public key.

### Creating a shared secret

- [`sharedSecretFromKeyAgreement(with:)`](privatekey/sharedsecretfromkeyagreement(with_)~0cd7ae.md) — Computes a shared secret with the provided public key from another party.
- [`SharedSecret`](../../sharedsecret.md) — A key agreement result from which you can derive a symmetric cryptographic key.

### Default Implementations

- [DiffieHellmanKeyAgreement Implementations](privatekey/diffiehellmankeyagreement-implementations.md)
- [HPKEDiffieHellmanPrivateKeyGeneration Implementations](privatekey/hpkediffiehellmanprivatekeygeneration-implementations.md)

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

- [`P521.KeyAgreement.PublicKey`](publickey.md) — A P-521 public key used for key agreement.
