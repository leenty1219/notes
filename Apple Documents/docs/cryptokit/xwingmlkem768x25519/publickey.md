---
title: "XWingMLKEM768X25519.PublicKey"
path: /documentation/cryptokit/xwingmlkem768x25519/publickey
url: https://developer.apple.com/documentation/cryptokit/xwingmlkem768x25519/publickey
kind: struct
module: Apple CryptoKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# XWingMLKEM768X25519.PublicKey

*Structure*

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
struct PublicKey
```

## Topics

### Accessing a key’s raw representation

- [`rawRepresentation`](publickey/rawrepresentation.md)

### Accessing the corresponding private key type

- [`XWingMLKEM768X25519.PublicKey.HPKEEphemeralPrivateKey`](publickey/hpkeephemeralprivatekey.md) — The type of the ephemeral private key associated with this public key.

### Initializers

- [`init(rawRepresentation:)`](publickey/init(rawrepresentation_)~0b0b8d.md)

### Default Implementations

- [HPKEKEMPublicKey Implementations](publickey/hpkekempublickey-implementations.md)
- [HPKEPublicKeySerialization Implementations](publickey/hpkepublickeyserialization-implementations.md)

## Relationships

### Conforms To

- [`Copyable`](../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Escapable`](../../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`HPKEKEMPublicKey`](../hpkekempublickey.md) — A type that represents the public key in HPKE
- [`HPKEPublicKeySerialization`](../hpkepublickeyserialization.md) — A type that [`HPKE`](../hpke.md) uses to encode the public key.
- [`KEMPublicKey`](../kempublickey.md) — The public key for a key encapsulation mechanism.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Keys

- [`XWingMLKEM768X25519.PrivateKey`](privatekey.md)
