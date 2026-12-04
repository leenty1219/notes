---
title: "HashedAuthenticationCode"
path: /documentation/cryptokit/hashedauthenticationcode
url: https://developer.apple.com/documentation/cryptokit/hashedauthenticationcode
kind: struct
module: Apple CryptoKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# HashedAuthenticationCode

*Structure*

A hash-based message authentication code.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
struct HashedAuthenticationCode<H> where H : HashFunction
```

## Topics

### Retrieving the code length

- [`byteCount`](hashedauthenticationcode/bytecount.md) — The number of bytes in the message authentication code.

### Describing a code

- [`description`](hashedauthenticationcode/description.md) — A human-readable description of the code.

## Relationships

### Conforms To

- [`ContiguousBytes`](../foundation/contiguousbytes.md) — A protocol that declares the type offers direct access to the underlying raw bytes in a contiguous manner.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`MessageAuthenticationCode`](messageauthenticationcode.md) — A type that represents a message authentication code.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`Sequence`](../swift/sequence.md) — A type that provides sequential, iterated access to its elements.

## See Also

### Working with codes

- [`HMAC.MAC`](hmac/mac.md) — An alias for a hash-based message authentication code.
- [`MessageAuthenticationCode`](messageauthenticationcode.md) — A type that represents a message authentication code.
