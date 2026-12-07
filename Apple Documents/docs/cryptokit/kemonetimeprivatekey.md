---
title: "KEMOneTimePrivateKey"
path: /documentation/cryptokit/kemonetimeprivatekey
url: https://developer.apple.com/documentation/cryptokit/kemonetimeprivatekey
kind: protocol
module: Apple CryptoKit
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# KEMOneTimePrivateKey

*Protocol*

A one-time private key for a key encapsulation mechanism, which can only decapsulate once but it does so faster.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
@preconcurrency protocol KEMOneTimePrivateKey : Sendable, ~Copyable
```

## Topics

### Associated Types

- [`PublicKey`](kemonetimeprivatekey/publickey-swift.associatedtype.md)

### Instance Properties

- [`publicKey`](kemonetimeprivatekey/publickey-swift.property.md) — The associated public key.

### Instance Methods

- [`decapsulate(_:)`](kemonetimeprivatekey/decapsulate(__)~2a9329.md) — Recovers a shared secret from an encapsulated representation.

### Type Methods

- [`generate()`](kemonetimeprivatekey/generate().md) — Generates a new random private key.

## Relationships

### Inherits From

- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

### Conforming Types

- [`MLKEM1024.OneTimePrivateKey`](mlkem1024/onetimeprivatekey.md)
- [`MLKEM768.OneTimePrivateKey`](mlkem768/onetimeprivatekey.md)
- [`XWingMLKEM768X25519.OneTimePrivateKey`](xwingmlkem768x25519/onetimeprivatekey.md)
