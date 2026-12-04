---
title: "ResolverSpecificationBuilder.Specification"
path: /documentation/appintents/resolverspecificationbuilder/specification
url: https://developer.apple.com/documentation/appintents/resolverspecificationbuilder/specification
kind: struct
module: App Intents
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# ResolverSpecificationBuilder.Specification

*Structure*

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
struct Specification<Output, each R> where Output : _IntentValue, repeat each R : Resolver
```

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`ResolverSpecification`](../resolverspecification.md) — An internal type that a resolver uses to convert data values.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`Sequence`](../../swift/sequence.md) — A type that provides sequential, iterated access to its elements.
