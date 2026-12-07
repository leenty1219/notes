---
title: "P384.Signing.ECDSASignature"
path: /documentation/cryptokit/p384/signing/ecdsasignature
url: https://developer.apple.com/documentation/cryptokit/p384/signing/ecdsasignature
kind: struct
module: Apple CryptoKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# P384.Signing.ECDSASignature

*Structure*

A P-384 elliptic curve digital signature algorithm (ECDSA) signature.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
struct ECDSASignature
```

## Topics

### Creating a signature

- [`init(derRepresentation:)`](ecdsasignature/init(derrepresentation_)~95255a.md) — Creates a P-384 digital signature from a Distinguished Encoding Rules (DER) encoded representation.
- [`init(rawRepresentation:)`](ecdsasignature/init(rawrepresentation_)~0b0b8d.md) — Creates a P-384 digital signature from a raw representation.

### Representing the signature

- [`derRepresentation`](ecdsasignature/derrepresentation.md) — A Distinguished Encoding Rules (DER) encoded representation of a P-384 digital signature.
- [`rawRepresentation`](ecdsasignature/rawrepresentation.md) — A raw data representation of a P-384 digital signature.

## Relationships

### Conforms To

- [`ContiguousBytes`](../../../foundation/contiguousbytes.md) — A protocol that declares the type offers direct access to the underlying raw bytes in a contiguous manner.
- [`Sendable`](../../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Creating a signature

- [`signature(for:)`](privatekey/signature(for_)-8nncg~76e7f9.md) — Generates an Elliptic Curve Digital Signature Algorithm (ECDSA) signature of the data you provide over the P-384 elliptic curve, using SHA-384 as the hash function.
- [`signature(for:)`](privatekey/signature(for_)-wrsj~00c4e5.md) — Generates an Elliptic Curve Digital Signature Algorithm (ECDSA) signature of the digest you provide over the P-384 elliptic curve.
