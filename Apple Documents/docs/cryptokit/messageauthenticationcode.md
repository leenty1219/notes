---
title: "MessageAuthenticationCode"
path: /documentation/cryptokit/messageauthenticationcode
url: https://developer.apple.com/documentation/cryptokit/messageauthenticationcode
kind: protocol
module: Apple CryptoKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# MessageAuthenticationCode

*Protocol*

A type that represents a message authentication code.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
@preconcurrency protocol MessageAuthenticationCode : ContiguousBytes, CustomStringConvertible, Hashable, Sendable, Sequence where Self.Element == UInt8
```

## Topics

### Retrieving the code length

- [`byteCount`](messageauthenticationcode/bytecount.md) — The number of bytes in the message authentication code.

### Comparing codes

- [`==(_:_:)`](messageauthenticationcode/==(____)-3rxc4~0f5677.md) — Returns a Boolean value indicating whether a message authentication code is equivalent to a collection of binary data.
- [`==(_:_:)`](messageauthenticationcode/==(____)-b90~b370ca.md) — Returns a Boolean value indicating whether two message authentication codes are equal.

### Default Implementations

- [CustomStringConvertible Implementations](messageauthenticationcode/customstringconvertible-implementations.md)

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

- [`HashedAuthenticationCode`](hashedauthenticationcode.md) — A hash-based message authentication code.

## See Also

### Working with codes

- [`HMAC.MAC`](hmac/mac.md) — An alias for a hash-based message authentication code.
- [`HashedAuthenticationCode`](hashedauthenticationcode.md) — A hash-based message authentication code.
