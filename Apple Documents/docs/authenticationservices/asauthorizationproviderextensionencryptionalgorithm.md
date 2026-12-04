---
title: "ASAuthorizationProviderExtensionEncryptionAlgorithm"
path: /documentation/authenticationservices/asauthorizationproviderextensionencryptionalgorithm
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationproviderextensionencryptionalgorithm
kind: struct
module: Authentication Services
platforms: "macOS 15.0+"
---

# ASAuthorizationProviderExtensionEncryptionAlgorithm

*Structure*

**Availability:** macOS 15.0+

```swift
struct ASAuthorizationProviderExtensionEncryptionAlgorithm
```

## Topics

### Initializers

- [`init(_:)`](asauthorizationproviderextensionencryptionalgorithm/init(__)~00a2b9.md)
- [`init(rawValue:)`](asauthorizationproviderextensionencryptionalgorithm/init(rawvalue_)~856649.md)

### Type Properties

- [`ecdhe_A256GCM`](asauthorizationproviderextensionencryptionalgorithm/ecdhe_a256gcm.md) — A encryption algorithm that uses NIST P-256 elliptic curve key agreement, ConcatKDF key derivation with a 256-bit digest, and the Advanced Encryption Standard cipher in Galois/Counter Mode with a key length of 256 bits.
- [`hpke_Curve25519_SHA256_ChachaPoly`](asauthorizationproviderextensionencryptionalgorithm/hpke_curve25519_sha256_chachapoly.md) — A cipher suite for HPKE that uses X25519 elliptic curve key agreement, SHA-2 key derivation with a 256-bit digest, and the ChaCha20 stream cipher with the Poly1305 message authentication code.
- [`hpke_P256_SHA256_AES_GCM_256`](asauthorizationproviderextensionencryptionalgorithm/hpke_p256_sha256_aes_gcm_256.md) — A cipher suite for HPKE that uses NIST P-256 elliptic curve key agreement, SHA-2 key derivation with a 256-bit digest, and the Advanced Encryption Standard cipher in Galois/Counter Mode with a key length of 256 bits.
- [`hpke_P384_SHA384_AES_GCM_256`](asauthorizationproviderextensionencryptionalgorithm/hpke_p384_sha384_aes_gcm_256.md) — A cipher suite that you use for HPKE using NIST P-384 elliptic curve key agreement, SHA-2 key derivation with a 384-bit digest, and the Advanced Encryption Standard cipher in Galois/Counter Mode with a key length of 256 bits.

## Relationships

### Conforms To

- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
