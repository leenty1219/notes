---
title: "RangeCheckingResolver"
path: /documentation/appintents/rangecheckingresolver
url: https://developer.apple.com/documentation/appintents/rangecheckingresolver
kind: protocol
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# RangeCheckingResolver

*Protocol*

An interface for validating that a value is within a parameter’s defined inclusive range.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
protocol RangeCheckingResolver : Resolver
```

## Topics

### Checking the range of a parameter

- [`checkParameterRangeContains(value:context:)`](rangecheckingresolver/checkparameterrangecontains(value_context_)~a2a055.md)

## Relationships

### Inherits From

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Resolver`](resolver.md) — An interface to convert a value from one type to a different type.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

### Conforming Types

- [`DoubleFromIntResolver`](doublefromintresolver.md)
- [`DoubleFromStringResolver`](doublefromstringresolver.md) — A resolver that converts a string into a double and validates the result is within the parameter’s inclusive range.
- [`DoubleResolver`](doubleresolver.md) — A resolver that validates a double is within the parameter’s inclusive range.
- [`IntFromDoubleResolver`](intfromdoubleresolver.md) — A resolver that converts a double into an integer using the specified rounding rule and validates the result is within the parameter’s inclusive range.
- [`IntFromStringResolver`](intfromstringresolver.md) — A resolver that converts a string into an integer in the specified base and validates the result is within the parameter’s inclusive range.
- [`IntResolver`](intresolver.md) — A resolver that validates an integer is within the parameter’s inclusive range.

## See Also

### Range validation

- [`RangeComparableProperty`](rangecomparableproperty.md)
