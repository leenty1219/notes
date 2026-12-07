---
title: "ASGeneratedPassword.Kind"
path: /documentation/authenticationservices/asgeneratedpassword/kind-swift.struct
url: https://developer.apple.com/documentation/authenticationservices/asgeneratedpassword/kind-swift.struct
kind: struct
module: Authentication Services
platforms: "iOS 26.2+, iPadOS 26.2+, Mac Catalyst 26.2+, visionOS 26.2+"
---

# ASGeneratedPassword.Kind

*Structure*

**Availability:** iOS 26.2+, iPadOS 26.2+, Mac Catalyst 26.2+, visionOS 26.2+

```swift
struct Kind
```

## Topics

### Initializers

- [`init(_:)`](kind-swift.struct/init(__)~00a2b9.md)
- [`init(rawValue:)`](kind-swift.struct/init(rawvalue_)~856649.md)

### Type Properties

- [`alphanumeric`](kind-swift.struct/alphanumeric.md) — A password that only contains alphanumeric characters.
- [`passphrase`](kind-swift.struct/passphrase.md) — A password that contains multiple words or phrases.
- [`strong`](kind-swift.struct/strong.md) — A password that contains alphanumeric characters and special characters.

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
