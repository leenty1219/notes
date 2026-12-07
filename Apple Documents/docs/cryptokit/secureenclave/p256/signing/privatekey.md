---
title: "SecureEnclave.P256.Signing.PrivateKey"
path: /documentation/cryptokit/secureenclave/p256/signing/privatekey
url: https://developer.apple.com/documentation/cryptokit/secureenclave/p256/signing/privatekey
kind: struct
module: Apple CryptoKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# SecureEnclave.P256.Signing.PrivateKey

*Structure*

A P-256 private key used for signing.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
struct PrivateKey
```

## Topics

### Creating a private key

- [`init(dataRepresentation:authenticationContext:)`](privatekey/init(datarepresentation_authenticationcontext_)~c0e12f.md) — Creates a P-256 private key for signing from a data representation of the key with the given authentication context.
- [`init(compactRepresentable:accessControl:authenticationContext:)`](privatekey/init(compactrepresentable_accesscontrol_authenticationcontext_)~96e230.md) — Creates a P-256 private key for signing with the specified access control.

### Representing the key

- [`dataRepresentation`](privatekey/datarepresentation.md) — A data representation of the private key.

### Getting the public key

- [`publicKey`](privatekey/publickey.md) — The corresponding public key.

### Generating a signature

- [`signature(for:)`](privatekey/signature(for_)-3xogs~2b62c6.md) — Generates an Elliptic Curve Digital Signature Algorithm (ECDSA) signature of the digest you provide over the P-256 elliptic curve.
- [`signature(for:)`](privatekey/signature(for_)-76j0u~39bd41.md) — Generates an elliptic curve digital signature algorithm (ECDSA) signature of the given data over the P-256 elliptic curve, using SHA-256 as the hash function.

### Initializers

- [`init(compactRepresentable:accessControl:)`](privatekey/init(compactrepresentable_accesscontrol_)~b13875.md) — Creates a P-256 private key for signing with the specified access control.
- [`init(dataRepresentation:)`](privatekey/init(datarepresentation_)~ef94b5.md) — Creates a P-256 private key for signing from the specified data representation.

## Relationships

### Conforms To

- [`Sendable`](../../../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
