---
title: "MLDSA65.PrivateKey"
path: /documentation/cryptokit/mldsa65/privatekey
url: https://developer.apple.com/documentation/cryptokit/mldsa65/privatekey
kind: struct
module: Apple CryptoKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# MLDSA65.PrivateKey

*Structure*

The private key for MLDSA65.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
struct PrivateKey
```

## Topics

### Creating a private key

- [`init()`](privatekey/init().md) — Creates a random MLDSA65 private key.
- [`init(integrityCheckedRepresentation:)`](privatekey/init(integritycheckedrepresentation_)~4567bb.md) — Initializes a private key from an integrity-checked data representation.
- [`init(seedRepresentation:publicKey:)`](privatekey/init(seedrepresentation_publickey_)~3b5b11.md) — Initializes a private key from the seed representation.

### Inspecting a private key’s properties

- [`integrityCheckedRepresentation`](privatekey/integritycheckedrepresentation.md) — The integrity-checked data representation of the private key.
- [`publicKey`](privatekey/publickey.md) — The associated public key.
- [`seedRepresentation`](privatekey/seedrepresentation.md) — The seed representation of the private key.

### Signing data

- [`signature(for:)`](privatekey/signature(for_)~63a1c0.md) — Generates a MLDSA65 signature.
- [`signature(for:context:)`](privatekey/signature(for_context_)~e1305c.md) — Generates a MLDSA65 signature, with context.

## Relationships

### Conforms To

- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Keys

- [`MLDSA65.PublicKey`](publickey.md) — The public key for MLDSA65.
