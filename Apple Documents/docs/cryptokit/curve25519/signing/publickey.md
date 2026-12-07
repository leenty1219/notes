---
title: "Curve25519.Signing.PublicKey"
path: /documentation/cryptokit/curve25519/signing/publickey
url: https://developer.apple.com/documentation/cryptokit/curve25519/signing/publickey
kind: struct
module: Apple CryptoKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# Curve25519.Signing.PublicKey

*Structure*

A Curve25519 public key used to verify cryptographic signatures.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
struct PublicKey
```

## Topics

### Creating a public key

- [`init(rawRepresentation:)`](publickey/init(rawrepresentation_)~0b0b8d.md) — Creates a Curve25519 public key from a data representation.

### Representing the key

- [`rawRepresentation`](publickey/rawrepresentation.md) — A representation of the public key.

### Verifying a signature

- [`isValidSignature(_:for:)`](publickey/isvalidsignature(__for_)~f5208e.md) — Verifies an EdDSA signature over Curve25519.

## Relationships

### Conforms To

- [`Sendable`](../../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Using keys

- [`Curve25519.Signing.PrivateKey`](privatekey.md) — A Curve25519 private key used to create cryptographic signatures.
