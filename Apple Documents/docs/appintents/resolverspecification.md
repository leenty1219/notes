---
title: "ResolverSpecification"
path: /documentation/appintents/resolverspecification
url: https://developer.apple.com/documentation/appintents/resolverspecification
kind: protocol
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# ResolverSpecification

*Protocol*

An internal type that a resolver uses to convert data values.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
protocol ResolverSpecification : Hashable, Sendable, Sequence where Self.Element == any Resolver
```

## Overview

Don’t use a [`ResolverSpecification`](resolverspecification.md) type directly in your code. The system uses this type internally to manage the resolution process.

## Topics

### Getting the value type

- [`Output`](resolverspecification/output.md)

## Relationships

### Inherits From

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`Sequence`](../swift/sequence.md) — A type that provides sequential, iterated access to its elements.

### Conforming Types

- [`EmptyResolverSpecification`](emptyresolverspecification.md)
- [`ResolverSpecificationBuilder.Specification`](resolverspecificationbuilder/specification.md)

## See Also

### Managing the resolution process

- [`EmptyResolverSpecification`](emptyresolverspecification.md)
- [`StringSearchCriteriaFromStringResolverSpecificification`](stringsearchcriteriafromstringresolverspecificification.md) — An internal type that a resolver uses to convert data values.
- [`ResolverSpecificationBuilder`](resolverspecificationbuilder.md) — A result builder that declaratively specifies a set of resolvers.
