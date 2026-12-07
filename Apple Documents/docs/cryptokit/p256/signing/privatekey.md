---
title: "P256.Signing.PrivateKey"
path: /documentation/cryptokit/p256/signing/privatekey
url: https://developer.apple.com/documentation/cryptokit/p256/signing/privatekey
kind: struct
module: Apple CryptoKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# P256.Signing.PrivateKey

*Structure*

A P-256 private key used to create cryptographic signatures.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
struct PrivateKey
```

## Topics

### Creating a private key

- [`init(rawRepresentation:)`](privatekey/init(rawrepresentation_)~0b0b8d.md) — Creates a P-256 private key for signing from a collection of bytes.
- [`init(compactRepresentable:)`](privatekey/init(compactrepresentable_)~930ecc.md) — Creates a random P-256 private key for signing.
- [`init(derRepresentation:)`](privatekey/init(derrepresentation_)~95255a.md) — Creates a P-256 private key for signing from a Distinguished Encoding Rules (DER) encoded representation.
- [`init(pemRepresentation:)`](privatekey/init(pemrepresentation_)~70c0d2.md) — Creates a P-256 private key for signing from a Privacy-Enhanced Mail PEM) representation.
- [`init(x963Representation:)`](privatekey/init(x963representation_)~5b74aa.md) — Creates a P-256 private key for signing from an ANSI x9.63 representation.

### Representing the key

- [`rawRepresentation`](privatekey/rawrepresentation.md) — A data representation of the private key.
- [`derRepresentation`](privatekey/derrepresentation.md) — A Distinguished Encoding Rules (DER) encoded representation of the private key.
- [`pemRepresentation`](privatekey/pemrepresentation.md) — A Privacy-Enhanced Mail (PEM) representation of the private key.
- [`x963Representation`](privatekey/x963representation.md) — An ANSI x9.63 representation of the private key.

### Finding the public key

- [`publicKey`](privatekey/publickey.md) — The corresponding public key.

### Creating a signature

- [`signature(for:)`](privatekey/signature(for_)-5h94p~2a47da.md) — Generates an Elliptic Curve Digital Signature Algorithm (ECDSA) signature of the data you provide over the P-256 elliptic curve, using SHA-256 as the hash function.
- [`signature(for:)`](privatekey/signature(for_)-1iyzc~52cd01.md) — Generates an Elliptic Curve Digital Signature Algorithm (ECDSA) signature of the digest you provide over the P-256 elliptic curve.
- [`P256.Signing.ECDSASignature`](ecdsasignature.md) — A P-256 elliptic curve digital signature algorithm (ECDSA) signature.

## Relationships

### Conforms To

- [`Sendable`](../../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Using keys

- [`P256.Signing.PublicKey`](publickey.md) — A P-256 public key used to verify cryptographic signatures.
