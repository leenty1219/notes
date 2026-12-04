---
title: "SHA512Digest"
path: /documentation/cryptokit/sha512digest
url: https://developer.apple.com/documentation/cryptokit/sha512digest
kind: struct
module: Apple CryptoKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# SHA512Digest

*Structure*

The output of a Secure Hashing Algorithm 2 (SHA-2) hash with a 512-bit digest.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
struct SHA512Digest
```

## Topics

### Inspecting the digest length

- [`byteCount`](sha512digest/bytecount.md) — The number of bytes in the digest.

### Describing a digest

- [`description`](sha512digest/description.md) — A human-readable description of the digest.

### Hashing a digest

- [`hash(into:)`](sha512digest/hash(into_)~6d50cb.md) — Hashes the essential components of the digest by feeding them into the given hash function.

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

## See Also

### Specifying the output type

- [`SHA512.Digest`](sha512/digest.md) — The digest type for a SHA512 hash function.
