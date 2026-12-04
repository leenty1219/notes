---
title: "P521.KeyAgreement"
path: /documentation/cryptokit/p521/keyagreement
url: https://developer.apple.com/documentation/cryptokit/p521/keyagreement
kind: enum
module: Apple CryptoKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# P521.KeyAgreement

*Enumeration*

A mechanism used to create a shared secret between two users by performing NIST P-521 elliptic curve Diffie Hellman (ECDH) key exchange.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
enum KeyAgreement
```

## Topics

### Using keys

- [`P521.KeyAgreement.PrivateKey`](keyagreement/privatekey.md) — A P-521 private key used for key agreement.
- [`P521.KeyAgreement.PublicKey`](keyagreement/publickey.md) — A P-521 public key used for key agreement.

## Relationships

### Conforms To

- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Performing operations

- [`P521.Signing`](signing.md) — A mechanism used to create or verify a cryptographic signature using the NIST P-521 elliptic curve digital signature algorithm (ECDSA).
