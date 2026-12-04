---
title: "XWingMLKEM768X25519.PrivateKey"
path: /documentation/cryptokit/xwingmlkem768x25519/privatekey
url: https://developer.apple.com/documentation/cryptokit/xwingmlkem768x25519/privatekey
kind: struct
module: Apple CryptoKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# XWingMLKEM768X25519.PrivateKey

*Structure*

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
struct PrivateKey
```

## Topics

### Creating a private key

- [`init(integrityCheckedRepresentation:)`](privatekey/init(integritycheckedrepresentation_)~4567bb.md)
- [`init(seedRepresentation:publicKey:)`](privatekey/init(seedrepresentation_publickey_)~3b5b11.md)

### Inspecting a private key’s properties

- [`integrityCheckedRepresentation`](privatekey/integritycheckedrepresentation.md)
- [`seedRepresentation`](privatekey/seedrepresentation.md)

## Relationships

### Conforms To

- [`Copyable`](../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Escapable`](../../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`HPKEKEMPrivateKey`](../hpkekemprivatekey.md) — A type that represents the private key in HPKE.
- [`HPKEKEMPrivateKeyGeneration`](../hpkekemprivatekeygeneration.md) — A type that represents the generation of private keys in HPKE
- [`KEMPrivateKey`](../kemprivatekey.md) — The private key for a key encapsulation mechanism.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Keys

- [`XWingMLKEM768X25519.PublicKey`](publickey.md)
