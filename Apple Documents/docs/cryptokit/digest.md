---
title: "Digest"
path: /documentation/cryptokit/digest
url: https://developer.apple.com/documentation/cryptokit/digest
kind: protocol
module: Apple CryptoKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# Digest

*Protocol*

A type that represents the output of a hash.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
@preconcurrency protocol Digest : ContiguousBytes, CustomStringConvertible, Hashable, Sendable, Sequence where Self.Element == UInt8
```

## Topics

### Getting the digest length

- [`byteCount`](digest/bytecount.md) — The number of bytes in the digest.

### Comparing digests

- [`==(_:_:)`](digest/==(____)-7yz3z~1aaf1c.md) — Determines whether a digest is equivalent to a collection of contiguous bytes.
- [`==(_:_:)`](digest/==(____)-6m59k~c82dc2.md) — Determines whether two digests are equal.

### Default Implementations

- [CustomStringConvertible Implementations](digest/customstringconvertible-implementations.md)

## Relationships

### Inherits From

- [`ContiguousBytes`](../foundation/contiguousbytes.md) — A protocol that declares the type offers direct access to the underlying raw bytes in a contiguous manner.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`Sequence`](../swift/sequence.md) — A type that provides sequential, iterated access to its elements.

### Conforming Types

- [`Insecure.MD5Digest`](insecure/md5digest.md) — The output of a MD5 hash.
- [`Insecure.SHA1Digest`](insecure/sha1digest.md) — The output of a SHA1 hash.
- [`SHA256Digest`](sha256digest.md) — The output of a Secure Hashing Algorithm 2 (SHA-2) hash with a 256-bit digest.
- [`SHA384Digest`](sha384digest.md) — The output of a Secure Hashing Algorithm 2 (SHA-2) hash with a 384-bit digest.
- [`SHA3_256Digest`](sha3_256digest.md) — The output of a Secure Hashing Algorithm 3 (SHA-2) hash with a 256-bit digest.
- [`SHA3_384Digest`](sha3_384digest.md) — The output of a Secure Hashing Algorithm 3 (SHA-2) hash with a 384-bit digest.
- [`SHA3_512Digest`](sha3_512digest.md) — The output of a Secure Hashing Algorithm 3 (SHA-2) hash with a 512-bit digest.
- [`SHA512Digest`](sha512digest.md) — The output of a Secure Hashing Algorithm 2 (SHA-2) hash with a 512-bit digest.

## See Also

### Specifying the output type

- [`Digest`](hashfunction/digest.md)
