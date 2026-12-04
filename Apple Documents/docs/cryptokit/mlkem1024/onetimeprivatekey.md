---
title: "MLKEM1024.OneTimePrivateKey"
path: /documentation/cryptokit/mlkem1024/onetimeprivatekey
url: https://developer.apple.com/documentation/cryptokit/mlkem1024/onetimeprivatekey
kind: struct
module: Apple CryptoKit
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# MLKEM1024.OneTimePrivateKey

*Structure*

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
struct OneTimePrivateKey
```

## Topics

### Initializers

- [`init()`](onetimeprivatekey/init().md) — Initializes a random one-time-use private key.

### Instance Properties

- [`publicKey`](onetimeprivatekey/publickey.md) — The corresponding public key.

### Instance Methods

- [`decapsulate(_:)`](onetimeprivatekey/decapsulate(__)~2a9329.md) — Decapsulate a shared secret.

### Type Methods

- [`generate()`](onetimeprivatekey/generate().md) — Generates a new, random one-time-use private key.

## Relationships

### Conforms To

- [`KEMOneTimePrivateKey`](../kemonetimeprivatekey.md) — A one-time private key for a key encapsulation mechanism, which can only decapsulate once but it does so faster.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
