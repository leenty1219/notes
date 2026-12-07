---
title: "Insecure.SHA1"
path: /documentation/cryptokit/insecure/sha1
url: https://developer.apple.com/documentation/cryptokit/insecure/sha1
kind: struct
module: Apple CryptoKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# Insecure.SHA1

*Structure*

An implementation of SHA1 hashing.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
struct SHA1
```

## Overview

The [`Insecure.SHA1`](sha1.md) hash implements the [`HashFunction`](../hashfunction.md) protocol to produce a SHA1 digest ([`Insecure.SHA1Digest`](sha1digest.md)).

You can compute the digest by calling the static `hash(data:)` method once. Alternatively, if the data that you want to hash is too large to fit in memory, you can compute the digest iteratively by creating a new hash instance, calling the `update(data:)` method repeatedly with blocks of data, and then calling the [`finalize()`](sha1/finalize().md) method to get the result.

> **Important**
>
> This hash algorithm isn’t considered cryptographically secure, but is provided for backward compatibility with older services that require it. For new services, prefer one of the secure hashes, like [`SHA512`](../sha512.md).

## Topics

### Specifying the output type

- [`Insecure.SHA1.Digest`](sha1/digest.md) — The digest type for a SHA1 hash function.
- [`Insecure.SHA1Digest`](sha1digest.md) — The output of a SHA1 hash.

### Reporting the hash length

- [`byteCount`](sha1/bytecount.md) — The number of bytes in a SHA1 digest.

### Computing a hash iteratively

- [`init()`](sha1/init().md) — Creates a SHA1 hash function.
- [`update(bufferPointer:)`](sha1/update(bufferpointer_)~d48f02.md) — Incrementally updates the hash function with the contents of the buffer.
- [`finalize()`](sha1/finalize().md) — Finalizes the hash function and returns the computed digest.

### Reporting hash function information

- [`blockByteCount`](sha1/blockbytecount.md) — The number of bytes that represents the hash function’s internal state.

## Relationships

### Conforms To

- [`Copyable`](../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Escapable`](../../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`HashFunction`](../hashfunction.md) — A type that performs cryptographically secure hashing.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Hashes

- [`Insecure.MD5`](md5.md) — An implementation of MD5 hashing.
