---
title: "EmptyResolverSpecification"
path: /documentation/appintents/emptyresolverspecification
url: https://developer.apple.com/documentation/appintents/emptyresolverspecification
kind: struct
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# EmptyResolverSpecification

*Structure*

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
struct EmptyResolverSpecification<Value> where Value : _IntentValue
```

## Topics

### Creating the specification type

- [`init()`](emptyresolverspecification/init().md)

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`ResolverSpecification`](resolverspecification.md) — An internal type that a resolver uses to convert data values.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`Sequence`](../swift/sequence.md) — A type that provides sequential, iterated access to its elements.

## See Also

### Managing the resolution process

- [`ResolverSpecification`](resolverspecification.md) — An internal type that a resolver uses to convert data values.
- [`StringSearchCriteriaFromStringResolverSpecificification`](stringsearchcriteriafromstringresolverspecificification.md) — An internal type that a resolver uses to convert data values.
- [`ResolverSpecificationBuilder`](resolverspecificationbuilder.md) — A result builder that declaratively specifies a set of resolvers.
