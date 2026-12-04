---
title: "KEMPrivateKey"
path: /documentation/cryptokit/kemprivatekey
url: https://developer.apple.com/documentation/cryptokit/kemprivatekey
kind: protocol
module: Apple CryptoKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# KEMPrivateKey

*Protocol*

The private key for a key encapsulation mechanism.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
@preconcurrency protocol KEMPrivateKey : Sendable
```

## Topics

### Associated Types

- [`PublicKey`](kemprivatekey/publickey-swift.associatedtype.md)

### Instance Properties

- [`publicKey`](kemprivatekey/publickey-swift.property.md) — The associated public key.

### Instance Methods

- [`decapsulate(_:)`](kemprivatekey/decapsulate(__)~2a9329.md) — Recovers a shared secret from an encapsulated representation.

### Type Methods

- [`generate()`](kemprivatekey/generate().md) — Generates a new random private key.

## Relationships

### Inherits From

- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

### Inherited By

- [`HPKEKEMPrivateKey`](hpkekemprivatekey.md) — A type that represents the private key in HPKE.
- [`HPKEKEMPrivateKeyGeneration`](hpkekemprivatekeygeneration.md) — A type that represents the generation of private keys in HPKE

### Conforming Types

- [`MLKEM1024.PrivateKey`](mlkem1024/privatekey.md) — A private key you use to decapsulate shared secrets with the Module-Lattice key encapsulation mechanism.
- [`MLKEM768.PrivateKey`](mlkem768/privatekey.md) — A private key you use to decapsulate shared secrets with the Module-Lattice key encapsulation mechanism.
- [`SecureEnclave.MLKEM1024.PrivateKey`](secureenclave/mlkem1024/privatekey.md)
- [`SecureEnclave.MLKEM768.PrivateKey`](secureenclave/mlkem768/privatekey.md)
- [`XWingMLKEM768X25519.PrivateKey`](xwingmlkem768x25519/privatekey.md)

## See Also

### KEM keys

- [`KEMPublicKey`](kempublickey.md) — The public key for a key encapsulation mechanism.
