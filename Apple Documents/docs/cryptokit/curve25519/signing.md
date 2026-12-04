---
title: "Curve25519.Signing"
path: /documentation/cryptokit/curve25519/signing
url: https://developer.apple.com/documentation/cryptokit/curve25519/signing
kind: enum
module: Apple CryptoKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# Curve25519.Signing

*Enumeration*

A mechanism used to create or verify a cryptographic signature using Ed25519.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
enum Signing
```

## Topics

### Using keys

- [`Curve25519.Signing.PrivateKey`](signing/privatekey.md) — A Curve25519 private key used to create cryptographic signatures.
- [`Curve25519.Signing.PublicKey`](signing/publickey.md) — A Curve25519 public key used to verify cryptographic signatures.

## Relationships

### Conforms To

- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Performing operations

- [`Curve25519.KeyAgreement`](keyagreement.md) — A mechanism used to create a shared secret between two users by performing X25519 key agreement.
