---
title: "P521.Signing"
path: /documentation/cryptokit/p521/signing
url: https://developer.apple.com/documentation/cryptokit/p521/signing
kind: enum
module: Apple CryptoKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# P521.Signing

*Enumeration*

A mechanism used to create or verify a cryptographic signature using the NIST P-521 elliptic curve digital signature algorithm (ECDSA).

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
enum Signing
```

## Topics

### Using keys

- [`P521.Signing.PrivateKey`](signing/privatekey.md) — A P-521 private key used to create cryptographic signatures.
- [`P521.Signing.PublicKey`](signing/publickey.md) — A P-521 public key used to verify cryptographic signatures.

### Structures

- [`P521.Signing.ECDSASignature`](signing/ecdsasignature.md) — A P-521 elliptic curve digital signature algorithm (ECDSA) signature.

## Relationships

### Conforms To

- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Performing operations

- [`P521.KeyAgreement`](keyagreement.md) — A mechanism used to create a shared secret between two users by performing NIST P-521 elliptic curve Diffie Hellman (ECDH) key exchange.
