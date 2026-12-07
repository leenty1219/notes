---
title: "HPKEKEMPrivateKeyGeneration"
path: /documentation/cryptokit/hpkekemprivatekeygeneration
url: https://developer.apple.com/documentation/cryptokit/hpkekemprivatekeygeneration
kind: protocol
module: Apple CryptoKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# HPKEKEMPrivateKeyGeneration

*Protocol*

A type that represents the generation of private keys in HPKE

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
@preconcurrency protocol HPKEKEMPrivateKeyGeneration : HPKEKEMPrivateKey
```

## Topics

### Initializers

- [`init()`](hpkekemprivatekeygeneration/init().md) — Creates a private key generator.

## Relationships

### Inherits From

- [`HPKEKEMPrivateKey`](hpkekemprivatekey.md) — A type that represents the private key in HPKE.
- [`KEMPrivateKey`](kemprivatekey.md) — The private key for a key encapsulation mechanism.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

### Conforming Types

- [`XWingMLKEM768X25519.PrivateKey`](xwingmlkem768x25519/privatekey.md)
