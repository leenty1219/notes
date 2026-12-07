---
title: "MLKEM1024.PublicKey"
path: /documentation/cryptokit/mlkem1024/publickey
url: https://developer.apple.com/documentation/cryptokit/mlkem1024/publickey
kind: struct
module: Apple CryptoKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# MLKEM1024.PublicKey

*Structure*

A public key you use to encapsulate shared secrets with the Module-Lattice key encapsulation mechanism.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
struct PublicKey
```

## Topics

### Creating a public key

- [`init(rawRepresentation:)`](publickey/init(rawrepresentation_)~0b0b8d.md) — Initializes a public key from a raw representation.

### Accessing a key’s raw representation

- [`rawRepresentation`](publickey/rawrepresentation.md) — A serialized representation of the public key.

### Encapsulating a shared secret

- [`encapsulate()`](publickey/encapsulate().md) — Generates and encapsulates a shared secret.

## Relationships

### Conforms To

- [`KEMPublicKey`](../kempublickey.md) — The public key for a key encapsulation mechanism.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Keys

- [`MLKEM1024.PrivateKey`](privatekey.md) — A private key you use to decapsulate shared secrets with the Module-Lattice key encapsulation mechanism.
