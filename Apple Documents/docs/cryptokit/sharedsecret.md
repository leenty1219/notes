---
title: "SharedSecret"
path: /documentation/cryptokit/sharedsecret
url: https://developer.apple.com/documentation/cryptokit/sharedsecret
kind: struct
module: Apple CryptoKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# SharedSecret

*Structure*

A key agreement result from which you can derive a symmetric cryptographic key.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
struct SharedSecret
```

## Overview

Generate a shared secret by calling your private key’s `sharedSecretFromKeyAgreement(publicKeyShare:)` method with the public key from another party. The other party computes the same secret by passing your public key to the the equivalent method on their own private key.

The shared secret isn’t suitable as a symmetric cryptographic key ([`SymmetricKey`](symmetrickey.md)) by itself. However, you use it to generate a key by calling either the [`hkdfDerivedSymmetricKey(using:salt:sharedInfo:outputByteCount:)`](sharedsecret/hkdfderivedsymmetrickey(using_salt_sharedinfo_outputbytecount_)~2e3c48.md) or [`x963DerivedSymmetricKey(using:sharedInfo:outputByteCount:)`](sharedsecret/x963derivedsymmetrickey(using_sharedinfo_outputbytecount_)~9a0648.md) method of the shared secret. After the other party does the same, then you both share a symmetric key suitable for creating a message authentication code like [`HMAC`](hmac.md), or for opening and closing a sealed box with a cipher like [`ChaChaPoly`](chachapoly.md) or [`AES`](aes.md).

## Topics

### Deriving keys

- [`hkdfDerivedSymmetricKey(using:salt:sharedInfo:outputByteCount:)`](sharedsecret/hkdfderivedsymmetrickey(using_salt_sharedinfo_outputbytecount_)~2e3c48.md) — Derives a symmetric encryption key from the secret using HKDF key derivation.
- [`x963DerivedSymmetricKey(using:sharedInfo:outputByteCount:)`](sharedsecret/x963derivedsymmetrickey(using_sharedinfo_outputbytecount_)~9a0648.md) — Derives a symmetric encryption key from the secret using x9.63 key derivation.

### Comparing shared secrets

- [`==(_:_:)`](sharedsecret/==(____)~01cdb1.md) — Determines whether a shared secret is equivalent to a collection of contiguous bytes.

## Relationships

### Conforms To

- [`ContiguousBytes`](../foundation/contiguousbytes.md) — A protocol that declares the type offers direct access to the underlying raw bytes in a contiguous manner.
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Public key cryptography

- [`Curve25519`](curve25519.md) — An elliptic curve that enables X25519 key agreement and Ed25519 signatures.
- [`P521`](p521.md) — An elliptic curve that enables NIST P-521 signatures and key agreement.
- [`P384`](p384.md) — An elliptic curve that enables NIST P-384 signatures and key agreement.
- [`P256`](p256.md) — An elliptic curve that enables NIST P-256 signatures and key agreement.
- [`SecureEnclave`](secureenclave.md) — A representation of a device’s hardware-based key manager.
- [`HPKE`](hpke.md) — A container for hybrid public key encryption (HPKE) operations.
