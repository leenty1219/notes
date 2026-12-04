---
title: "AttributedStringFromStringResolver"
path: /documentation/appintents/attributedstringfromstringresolver
url: https://developer.apple.com/documentation/appintents/attributedstringfromstringresolver
kind: struct
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# AttributedStringFromStringResolver

*Structure*

A resolver that converts a string into an attributed string.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
struct AttributedStringFromStringResolver
```

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Resolver`](resolver.md) — An interface to convert a value from one type to a different type.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### String resolution

- [`StringFromDoubleResolver`](stringfromdoubleresolver.md) — A resolver that converts a double into a string.
- [`StringFromIntResolver`](stringfromintresolver.md) — A resolver that converts one or more integers into one or more strings.
