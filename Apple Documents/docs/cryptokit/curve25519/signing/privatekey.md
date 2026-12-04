---
title: "Curve25519.Signing.PrivateKey"
path: /documentation/cryptokit/curve25519/signing/privatekey
url: https://developer.apple.com/documentation/cryptokit/curve25519/signing/privatekey
kind: struct
module: Apple CryptoKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# Curve25519.Signing.PrivateKey

*Structure*

A Curve25519 private key used to create cryptographic signatures.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
struct PrivateKey
```

## Topics

### Creating a private key

- [`init()`](privatekey/init().md) — Creates a random Curve25519 private key for signing.
- [`init(rawRepresentation:)`](privatekey/init(rawrepresentation_)~0b0b8d.md) — Creates a Curve25519 private key for signing from a data representation.

### Reporting the private key

- [`rawRepresentation`](privatekey/rawrepresentation.md) — The raw representation of the key as a collection of contiguous bytes.

### Finding the public key

- [`publicKey`](privatekey/publickey.md) — The corresponding public key.

### Creating a signature

- [`signature(for:)`](privatekey/signature(for_)~63a1c0.md) — Generates an EdDSA signature over Curve25519.

## Relationships

### Conforms To

- [`Sendable`](../../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Using keys

- [`Curve25519.Signing.PublicKey`](publickey.md) — A Curve25519 public key used to verify cryptographic signatures.
