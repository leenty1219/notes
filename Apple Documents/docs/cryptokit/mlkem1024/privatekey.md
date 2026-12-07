---
title: "MLKEM1024.PrivateKey"
path: /documentation/cryptokit/mlkem1024/privatekey
url: https://developer.apple.com/documentation/cryptokit/mlkem1024/privatekey
kind: struct
module: Apple CryptoKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# MLKEM1024.PrivateKey

*Structure*

A private key you use to decapsulate shared secrets with the Module-Lattice key encapsulation mechanism.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
struct PrivateKey
```

## Topics

### Creating a private key

- [`generate()`](privatekey/generate().md) — Generates a new, random private key.
- [`init()`](privatekey/init().md) — Initializes a random private key.
- [`init(integrityCheckedRepresentation:)`](privatekey/init(integritycheckedrepresentation_)~4567bb.md) — Initializes a private key from an integrity-checked representation.
- [`init(seedRepresentation:publicKey:)`](privatekey/init(seedrepresentation_publickey_)~3b5b11.md) — Initializes a private key from a seed representation and optional public key.

### Inspecting a private key’s properties

- [`integrityCheckedRepresentation`](privatekey/integritycheckedrepresentation.md) — An integrity-checked representation of the private key.
- [`publicKey`](privatekey/publickey.md) — The corresponding public key.
- [`seedRepresentation`](privatekey/seedrepresentation.md) — The private key’s seed representation.

### Decapsulating shared secrets

- [`decapsulate(_:)`](privatekey/decapsulate(__)~2a9329.md) — Decapsulate a shared secret.

## Relationships

### Conforms To

- [`KEMPrivateKey`](../kemprivatekey.md) — The private key for a key encapsulation mechanism.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Keys

- [`MLKEM1024.PublicKey`](publickey.md) — A public key you use to encapsulate shared secrets with the Module-Lattice key encapsulation mechanism.
