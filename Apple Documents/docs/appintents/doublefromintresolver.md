---
title: "DoubleFromIntResolver"
path: /documentation/appintents/doublefromintresolver
url: https://developer.apple.com/documentation/appintents/doublefromintresolver
kind: struct
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# DoubleFromIntResolver

*Structure*

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
struct DoubleFromIntResolver
```

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RangeCheckingResolver`](rangecheckingresolver.md) — An interface for validating that a value is within a parameter’s defined inclusive range.
- [`Resolver`](resolver.md) — An interface to convert a value from one type to a different type.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Floating-point resolution

- [`DoubleFromStringResolver`](doublefromstringresolver.md) — A resolver that converts a string into a double and validates the result is within the parameter’s inclusive range.
- [`DoubleResolver`](doubleresolver.md) — A resolver that validates a double is within the parameter’s inclusive range.
