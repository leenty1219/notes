---
title: "SecureEnclave.P256.KeyAgreement.PrivateKey"
path: /documentation/cryptokit/secureenclave/p256/keyagreement/privatekey
url: https://developer.apple.com/documentation/cryptokit/secureenclave/p256/keyagreement/privatekey
kind: struct
module: Apple CryptoKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# SecureEnclave.P256.KeyAgreement.PrivateKey

*Structure*

A P-256 private key used for key agreement.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
struct PrivateKey
```

## Topics

### Creating a private key

- [`init(dataRepresentation:authenticationContext:)`](privatekey/init(datarepresentation_authenticationcontext_)~c0e12f.md) — Creates a P-256 private key for key agreement from a data representation of the key with the given authentication context.
- [`init(compactRepresentable:accessControl:authenticationContext:)`](privatekey/init(compactrepresentable_accesscontrol_authenticationcontext_)~96e230.md) — Creates a P-256 private key for key agreement with the specified access control.

### Representing the key

- [`dataRepresentation`](privatekey/datarepresentation.md) — A data representation of the private key.

### Finding the public key

- [`publicKey`](privatekey/publickey.md) — The corresponding public key.

### Creating a shared secret

- [`sharedSecretFromKeyAgreement(with:)`](privatekey/sharedsecretfromkeyagreement(with_)~0cd7ae.md) — Computes a shared secret with the provided public key from another party.
- [`SharedSecret`](../../../sharedsecret.md) — A key agreement result from which you can derive a symmetric cryptographic key.

### Initializers

- [`init(compactRepresentable:accessControl:)`](privatekey/init(compactrepresentable_accesscontrol_)~b13875.md) — Creates a P-256 private key for key agreement with the specified access control.
- [`init(dataRepresentation:)`](privatekey/init(datarepresentation_)~ef94b5.md) — Creates a P-256 private key for key agreement from the specified data representation.

### Default Implementations

- [DiffieHellmanKeyAgreement Implementations](privatekey/diffiehellmankeyagreement-implementations.md)

## Relationships

### Conforms To

- [`Copyable`](../../../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`DiffieHellmanKeyAgreement`](../../../diffiehellmankeyagreement.md) — A Diffie-Hellman Key Agreement Key
- [`Escapable`](../../../../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`HPKEDiffieHellmanPrivateKey`](../../../hpkediffiehellmanprivatekey.md) — A type that represents the private key in a Diffie-Hellman key exchange.
- [`Sendable`](../../../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
