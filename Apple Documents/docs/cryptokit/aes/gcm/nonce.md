---
title: "AES.GCM.Nonce"
path: /documentation/cryptokit/aes/gcm/nonce
url: https://developer.apple.com/documentation/cryptokit/aes/gcm/nonce
kind: struct
module: Apple CryptoKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# AES.GCM.Nonce

*Structure*

A value used once during a cryptographic operation and then discarded.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
struct Nonce
```

## Overview

Don’t reuse the same nonce for multiple calls to encryption APIs. It’s critical that nonces are unique per call to encryption APIs in order to protect the integrity of the encryption.

## Topics

### Creating a nonce

- [`init()`](nonce/init().md) — Creates a new random nonce.
- [`init(data:)`](nonce/init(data_)~bd64cf.md) — Creates a nonce from the given data.

### Iterating over a nonce’s bytes

- [`makeIterator()`](nonce/makeiterator().md) — Returns an iterator over the elements of the nonce.

### Initializers

- [`init(copying:)`](nonce/init(copying_)~6607d7.md) — Creates a nonce from the given data.

### Instance Properties

- [`bytes`](nonce/bytes.md) — The bytes stored in the nonce.
- [`count`](nonce/count.md) — The number of bytes stored in the nonce.

## Relationships

### Conforms To

- [`ContiguousBytes`](../../../foundation/contiguousbytes.md) — A protocol that declares the type offers direct access to the underlying raw bytes in a contiguous manner.
- [`Sendable`](../../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`Sequence`](../../../swift/sequence.md) — A type that provides sequential, iterated access to its elements.
