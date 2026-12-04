---
title: "SymmetricKeySize"
path: /documentation/cryptokit/symmetrickeysize
url: https://developer.apple.com/documentation/cryptokit/symmetrickeysize
kind: struct
module: Apple CryptoKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# SymmetricKeySize

*Structure*

The sizes that a symmetric cryptographic key can take.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
struct SymmetricKeySize
```

## Overview

When creating a new [`SymmetricKey`](symmetrickey.md) instance with a call to its [`init(size:)`](symmetrickey/init(size_)~7fc923.md) initializer, you typically use one of the standard key sizes, like [`bits128`](symmetrickeysize/bits128.md), [`bits192`](symmetrickeysize/bits192.md), or [`bits256`](symmetrickeysize/bits256.md). When you need a key with a non-standard length, use the [`init(bitCount:)`](symmetrickeysize/init(bitcount_)~c5564a.md) initializer to create a `SymmetricKeySize` instance with a custom bit count.

## Topics

### Using standard key lengths

- [`bits128`](symmetrickeysize/bits128.md) — A size of 128 bits.
- [`bits192`](symmetrickeysize/bits192.md) — A size of 192 bits.
- [`bits256`](symmetrickeysize/bits256.md) — A size of 256 bits.

### Creating a nonstandard key length

- [`init(bitCount:)`](symmetrickeysize/init(bitcount_)~c5564a.md) — Creates a new key size of the given length.

### Getting the length

- [`bitCount`](symmetrickeysize/bitcount.md) — The number of bits in the key.

## Relationships

### Conforms To

- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Message authentication codes

- [`HMAC`](hmac.md) — A hash-based message authentication algorithm.
- [`SymmetricKey`](symmetrickey.md) — A symmetric cryptographic key.
