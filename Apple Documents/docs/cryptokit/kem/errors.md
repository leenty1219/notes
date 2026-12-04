---
title: "KEM.Errors"
path: /documentation/cryptokit/kem/errors
url: https://developer.apple.com/documentation/cryptokit/kem/errors
kind: enum
module: Apple CryptoKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# KEM.Errors

*Enumeration*

Errors that CryptoKit throws when it encounters problems in key encapsulation mechanism (KEM) operations.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
enum Errors
```

## Topics

### Enumeration Cases

- [`KEM.Errors.invalidSeed`](errors/invalidseed.md) — The seed value supplied for deriving a key isn’t valid.
- [`KEM.Errors.publicKeyMismatchDuringInitialization`](errors/publickeymismatchduringinitialization.md) — The public key CryptoKit receives when it initializes a key encapsulation operation doesn’t match the expected value.

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Error`](../../swift/error.md) — A type representing an error value that can be thrown.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
