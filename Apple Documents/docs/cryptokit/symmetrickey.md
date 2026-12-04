---
title: "SymmetricKey"
path: /documentation/cryptokit/symmetrickey
url: https://developer.apple.com/documentation/cryptokit/symmetrickey
kind: struct
module: Apple CryptoKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# SymmetricKey

*Structure*

A symmetric cryptographic key.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
struct SymmetricKey
```

## Overview

You typically derive a symmetric key from an instance of a shared secret ([`SharedSecret`](sharedsecret.md)) that you obtain through key agreement. You use a symmetric key to compute a message authentication code like [`HMAC`](hmac.md), or to open and close a sealed box ([`ChaChaPoly.SealedBox`](chachapoly/sealedbox.md) or [`AES.GCM.SealedBox`](aes/gcm/sealedbox.md)) using a cipher like [`ChaChaPoly`](chachapoly.md) or [`AES`](aes.md).

## Topics

### Creating a key

- [`init(data:)`](symmetrickey/init(data_)~bd64cf.md) — Creates a key from the given data.
- [`init(size:)`](symmetrickey/init(size_)~7fc923.md) — Generates a new random key of the given size.

### Getting the key length

- [`bitCount`](symmetrickey/bitcount.md) — The number of bits in the key.

### Initializers

- [`init(copying:)`](symmetrickey/init(copying_)~6607d7.md) — Creates a key from the given data.
- [`init(copyingWithZeroing:)`](symmetrickey/init(copyingwithzeroing_)~bde2d9.md) — Creates a key from the given data, zeroing out the bytes afterward.
- [`init(size:initializingWith:)`](symmetrickey/init(size_initializingwith_)~8a9c1e.md) — Creates a new key of the given size where the key contents are initialized via a callback.

### Instance Properties

- [`bytes`](symmetrickey/bytes.md) — Access the raw bytes of the key.

## Relationships

### Conforms To

- [`ContiguousBytes`](../foundation/contiguousbytes.md) — A protocol that declares the type offers direct access to the underlying raw bytes in a contiguous manner.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Message authentication codes

- [`HMAC`](hmac.md) — A hash-based message authentication algorithm.
- [`SymmetricKeySize`](symmetrickeysize.md) — The sizes that a symmetric cryptographic key can take.
