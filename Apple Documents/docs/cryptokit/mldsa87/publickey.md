---
title: "MLDSA87.PublicKey"
path: /documentation/cryptokit/mldsa87/publickey
url: https://developer.apple.com/documentation/cryptokit/mldsa87/publickey
kind: struct
module: Apple CryptoKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# MLDSA87.PublicKey

*Structure*

The public key for MLDSA87.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
struct PublicKey
```

## Topics

### Creating a public key

- [`init(rawRepresentation:)`](publickey/init(rawrepresentation_)~0b0b8d.md) — Parses a public key from a serialized representation.

### Getting the raw representation

- [`rawRepresentation`](publickey/rawrepresentation.md) — A serialized representation of the public key.

### Instance Methods

- [`isValidSignature(_:for:)`](publickey/isvalidsignature(__for_)~f5208e.md) — Verifies a MLDSA87 signature.
- [`isValidSignature(_:for:context:)`](publickey/isvalidsignature(__for_context_)~d0a00c.md) — Verifies a MLDSA87 signature, in a specific context.

## Relationships

### Conforms To

- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Keys

- [`MLDSA87.PrivateKey`](privatekey.md) — The private key for MLDSA87.
