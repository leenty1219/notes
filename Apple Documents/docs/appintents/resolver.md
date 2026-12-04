---
title: "Resolver"
path: /documentation/appintents/resolver
url: https://developer.apple.com/documentation/appintents/resolver
kind: protocol
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# Resolver

*Protocol*

An interface to convert a value from one type to a different type.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
protocol Resolver : Hashable, Sendable
```

## Topics

### Resolving the type

- [`resolve(from:context:)`](resolver/resolve(from_context_)~c4f85f.md) — Converts the specified value into the expected data type.
- [`Input`](resolver/input.md)
- [`Output`](resolver/output.md)

### Managing the resolution process

- [`ResolverSpecification`](resolverspecification.md) — An internal type that a resolver uses to convert data values.
- [`EmptyResolverSpecification`](emptyresolverspecification.md)
- [`StringSearchCriteriaFromStringResolverSpecificification`](stringsearchcriteriafromstringresolverspecificification.md) — An internal type that a resolver uses to convert data values.
- [`ResolverSpecificationBuilder`](resolverspecificationbuilder.md) — A result builder that declaratively specifies a set of resolvers.

### Type Aliases

- [`Resolver.Context`](resolver/context.md)

## Relationships

### Inherits From

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

### Inherited By

- [`RangeCheckingResolver`](rangecheckingresolver.md) — An interface for validating that a value is within a parameter’s defined inclusive range.

### Conforming Types

- [`AttributedStringFromStringResolver`](attributedstringfromstringresolver.md) — A resolver that converts a string into an attributed string.
- [`BoolFromStringResolver`](boolfromstringresolver.md) — A resolver that converts a string into a Boolean, optionally using a localized display name.
- [`DoubleFromIntResolver`](doublefromintresolver.md)
- [`DoubleFromStringResolver`](doublefromstringresolver.md) — A resolver that converts a string into a double and validates the result is within the parameter’s inclusive range.
- [`DoubleResolver`](doubleresolver.md) — A resolver that validates a double is within the parameter’s inclusive range.
- [`IntFromDoubleResolver`](intfromdoubleresolver.md) — A resolver that converts a double into an integer using the specified rounding rule and validates the result is within the parameter’s inclusive range.
- [`IntFromStringResolver`](intfromstringresolver.md) — A resolver that converts a string into an integer in the specified base and validates the result is within the parameter’s inclusive range.
- [`IntResolver`](intresolver.md) — A resolver that validates an integer is within the parameter’s inclusive range.
- [`StringFromDoubleResolver`](stringfromdoubleresolver.md) — A resolver that converts a double into a string.
- [`StringFromIntResolver`](stringfromintresolver.md) — A resolver that converts one or more integers into one or more strings.
- [`StringSearchCriteriaFromStringResolverSpecificification`](stringsearchcriteriafromstringresolverspecificification.md) — An internal type that a resolver uses to convert data values.
- [`URLFromStringResolver`](urlfromstringresolver.md) — A resolver that converts a string into a URL.
