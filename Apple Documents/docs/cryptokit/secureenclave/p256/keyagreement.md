---
title: "SecureEnclave.P256.KeyAgreement"
path: /documentation/cryptokit/secureenclave/p256/keyagreement
url: https://developer.apple.com/documentation/cryptokit/secureenclave/p256/keyagreement
kind: enum
module: Apple CryptoKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# SecureEnclave.P256.KeyAgreement

*Enumeration*

A mechanism used to create a shared secret between two users by performing NIST P-256 elliptic curve Diffie Hellman (ECDH) key exchange within the Secure Enclave.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
enum KeyAgreement
```

## Topics

### Using keys

- [`SecureEnclave.P256.KeyAgreement.PrivateKey`](keyagreement/privatekey.md) — A P-256 private key used for key agreement.

## Relationships

### Conforms To

- [`Sendable`](../../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Performing operations

- [`SecureEnclave.P256.Signing`](signing.md) — A mechanism used to create or verify a cryptographic signature using the NIST P-256 elliptic curve digital signature algorithm (ECDSA) within the Secure Enclave.
