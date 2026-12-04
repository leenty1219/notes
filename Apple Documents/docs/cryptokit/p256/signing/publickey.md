---
title: "P256.Signing.PublicKey"
path: /documentation/cryptokit/p256/signing/publickey
url: https://developer.apple.com/documentation/cryptokit/p256/signing/publickey
kind: struct
module: Apple CryptoKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# P256.Signing.PublicKey

*Structure*

A P-256 public key used to verify cryptographic signatures.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
struct PublicKey
```

## Topics

### Creating a key

- [`init(rawRepresentation:)`](publickey/init(rawrepresentation_)~0b0b8d.md) — Creates a P-256 public key for signing from a collection of bytes.
- [`init(compactRepresentation:)`](publickey/init(compactrepresentation_)~2ed3c6.md) — Creates a P-256 public key for signing from a compact representation of the key.
- [`init(compressedRepresentation:)`](publickey/init(compressedrepresentation_)~3c9d88.md) — Creates a P-256 public key for signing from a compressed representation of the key.
- [`init(derRepresentation:)`](publickey/init(derrepresentation_)~95255a.md) — Creates a P-256 public key for signing from a Distinguished Encoding Rules (DER) encoded representation.
- [`init(pemRepresentation:)`](publickey/init(pemrepresentation_)~70c0d2.md) — Creates a P-256 public key for signing from a Privacy-Enhanced Mail (PEM) representation.
- [`init(x963Representation:)`](publickey/init(x963representation_)~5b74aa.md) — Creates a P-256 public key for signing from an ANSI x9.63 representation.

### Representing the key

- [`rawRepresentation`](publickey/rawrepresentation.md) — A full representation of the public key.
- [`compactRepresentation`](publickey/compactrepresentation.md) — A compact representation of the public key.
- [`compressedRepresentation`](publickey/compressedrepresentation.md) — A compressed representation of the public key.
- [`derRepresentation`](publickey/derrepresentation.md) — A Distinguished Encoding Rules (DER) encoded representation of the public key.
- [`pemRepresentation`](publickey/pemrepresentation.md) — A Privacy-Enhanced Mail (PEM) representation of the public key.
- [`x963Representation`](publickey/x963representation.md) — An ANSI x9.63 representation of the public key.

### Verifying a signature

- [`isValidSignature(_:for:)`](publickey/isvalidsignature(__for_)-3da2m~d9f728.md) — Verifies an elliptic curve digital signature algorithm (ECDSA) signature on a block of data over the P-256 elliptic curve.
- [`isValidSignature(_:for:)`](publickey/isvalidsignature(__for_)-2rsb5~10fba0.md) — Verifies an elliptic curve digital signature algorithm (ECDSA) signature on a digest over the P-256 elliptic curve.
- [`P256.Signing.ECDSASignature`](ecdsasignature.md) — A P-256 elliptic curve digital signature algorithm (ECDSA) signature.

## Relationships

### Conforms To

- [`Sendable`](../../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Using keys

- [`P256.Signing.PrivateKey`](privatekey.md) — A P-256 private key used to create cryptographic signatures.
