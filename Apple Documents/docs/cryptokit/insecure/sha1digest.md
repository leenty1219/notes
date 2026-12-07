---
title: "Insecure.SHA1Digest"
path: /documentation/cryptokit/insecure/sha1digest
url: https://developer.apple.com/documentation/cryptokit/insecure/sha1digest
kind: struct
module: Apple CryptoKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# Insecure.SHA1Digest

*Structure*

The output of a SHA1 hash.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
struct SHA1Digest
```

## Topics

### Inspecting the digest length

- [`byteCount`](sha1digest/bytecount.md) — The number of bytes in the digest.

### Describing a digest

- [`description`](sha1digest/description.md) — A human-readable description of the digest.

### Hasing a digest

- [`hash(into:)`](sha1digest/hash(into_)~6d50cb.md) — Hashes the essential components of the digest by feeding them into the given hash function.

## Relationships

### Conforms To

- [`ContiguousBytes`](../../foundation/contiguousbytes.md) — A protocol that declares the type offers direct access to the underlying raw bytes in a contiguous manner.
- [`Copyable`](../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomStringConvertible`](../../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Digest`](../digest.md) — A type that represents the output of a hash.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`Sequence`](../../swift/sequence.md) — A type that provides sequential, iterated access to its elements.

## See Also

### Specifying the output type

- [`Insecure.SHA1.Digest`](sha1/digest.md) — The digest type for a SHA1 hash function.
