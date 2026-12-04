---
title: "HashFunction"
path: /documentation/cryptokit/hashfunction
url: https://developer.apple.com/documentation/cryptokit/hashfunction
kind: protocol
module: Apple CryptoKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# HashFunction

*Protocol*

A type that performs cryptographically secure hashing.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
@preconcurrency protocol HashFunction : Sendable
```

## Overview

The [`HashFunction`](hashfunction.md) protocol describes an interface for computing a fixed-length digest from an arbitrarily large collection of bytes. Because the digest is small, you can quickly compare the digests to detect a difference in two corresponding data sets. Alternatively, transmit or store data with its digest to detect changes introduced after initially calculating the digest.

Use one of the protocol’s adopters, like [`SHA256`](sha256.md), [`SHA384`](sha384.md), or [`SHA512`](sha512.md), to output a digest whose value varies significantly over even small differences in the input data.

Checking a digest doesn’t guard against changes made by a malicious user who also changes the digest to match. To handle this, compute a message authentication code (MAC) like [`HMAC`](hmac.md) instead. MACs rely on hashing, but incorporate a secret cryptographic key into the digest computation. Only a user that has the key can generate a valid MAC.

## Topics

### Specifying the output type

- [`Digest`](hashfunction/digest.md)
- [`Digest`](digest.md) — A type that represents the output of a hash.

### Computing a hash in one call

- [`hash(data:)`](hashfunction/hash(data_)~22950b.md) — Computes the digest of the bytes in the given data instance and returns the computed digest.

### Computing a hash iteratively

- [`init()`](hashfunction/init().md) — Creates a hash function.
- [`update(data:)`](hashfunction/update(data_)~b24748.md) — Incrementally updates the hash function with the given data.
- [`update(bufferPointer:)`](hashfunction/update(bufferpointer_)~d48f02.md) — Incrementally updates the hash function with the contents of the buffer.
- [`finalize()`](hashfunction/finalize().md) — Finalizes the hash function and returns the computed digest.

### Inspecting hash information

- [`blockByteCount`](hashfunction/blockbytecount.md) — The number of bytes that represents the hash function’s internal state.

### Instance Methods

- [`update(bytes:)`](hashfunction/update(bytes_)~1f502c.md)

### Type Methods

- [`hash(bytes:)`](hashfunction/hash(bytes_)~b408ef.md) — Computes a digest of a span of bytes.

## Relationships

### Inherits From

- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

### Conforming Types

- [`Insecure.MD5`](insecure/md5.md) — An implementation of MD5 hashing.
- [`Insecure.SHA1`](insecure/sha1.md) — An implementation of SHA1 hashing.
- [`SHA256`](sha256.md) — An implementation of Secure Hashing Algorithm 2 (SHA-2) hashing with a 256-bit digest.
- [`SHA384`](sha384.md) — An implementation of Secure Hashing Algorithm 2 (SHA-2) hashing with a 384-bit digest.
- [`SHA3_256`](sha3_256.md) — An implementation of Secure Hashing Algorithm 3 (SHA-3) hashing with a 256-bit digest.
- [`SHA3_384`](sha3_384.md) — An implementation of Secure Hashing Algorithm 3 (SHA-3) hashing with a 384-bit digest.
- [`SHA3_512`](sha3_512.md) — An implementation of Secure Hashing Algorithm 3 (SHA-3) hashing with a 512-bit digest.
- [`SHA512`](sha512.md) — An implementation of Secure Hashing Algorithm 2 (SHA-2) hashing with a 512-bit digest.

## See Also

### Cryptographically secure hashes

- [`SHA512`](sha512.md) — An implementation of Secure Hashing Algorithm 2 (SHA-2) hashing with a 512-bit digest.
- [`SHA384`](sha384.md) — An implementation of Secure Hashing Algorithm 2 (SHA-2) hashing with a 384-bit digest.
- [`SHA256`](sha256.md) — An implementation of Secure Hashing Algorithm 2 (SHA-2) hashing with a 256-bit digest.
