---
title: "SHA3_384Digest"
path: /documentation/cryptokit/sha3_384digest
url: https://developer.apple.com/documentation/cryptokit/sha3_384digest
kind: struct
module: Apple CryptoKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# SHA3_384Digest

*Structure*

The output of a Secure Hashing Algorithm 3 (SHA-2) hash with a 384-bit digest.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
struct SHA3_384Digest
```

## Topics

### Instance Properties

- [`description`](sha3_384digest/description.md) — A human-readable description of the digest.

### Instance Methods

- [`hash(into:)`](sha3_384digest/hash(into_)~6d50cb.md) — Hashes the essential components of the digest by feeding them into the given hash function.

### Type Properties

- [`byteCount`](sha3_384digest/bytecount.md) — The number of bytes in the digest.

## Relationships

### Conforms To

- [`ContiguousBytes`](../foundation/contiguousbytes.md) — A protocol that declares the type offers direct access to the underlying raw bytes in a contiguous manner.
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Digest`](digest.md) — A type that represents the output of a hash.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`Sequence`](../swift/sequence.md) — A type that provides sequential, iterated access to its elements.
