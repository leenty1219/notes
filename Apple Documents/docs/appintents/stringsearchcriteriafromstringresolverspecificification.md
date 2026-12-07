---
title: "StringSearchCriteriaFromStringResolverSpecificification"
path: /documentation/appintents/stringsearchcriteriafromstringresolverspecificification
url: https://developer.apple.com/documentation/appintents/stringsearchcriteriafromstringresolverspecificification
kind: struct
module: App Intents
platforms: "iOS 17.2+, iPadOS 17.2+, Mac Catalyst 17.2+, macOS 14.2+, tvOS 17.2+, visionOS, watchOS 10.2+"
---

# StringSearchCriteriaFromStringResolverSpecificification

*Structure*

An internal type that a resolver uses to convert data values.

**Availability:** iOS 17.2+, iPadOS 17.2+, Mac Catalyst 17.2+, macOS 14.2+, tvOS 17.2+, visionOS, watchOS 10.2+

```swift
struct StringSearchCriteriaFromStringResolverSpecificification
```

## Overview

Don’t use a `StringSearchCriteriaFromStringResolverSpecificification` type directly in your code. The system uses this type internally to manage the resolution process.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Resolver`](resolver.md) — An interface to convert a value from one type to a different type.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Managing the resolution process

- [`ResolverSpecification`](resolverspecification.md) — An internal type that a resolver uses to convert data values.
- [`EmptyResolverSpecification`](emptyresolverspecification.md)
- [`ResolverSpecificationBuilder`](resolverspecificationbuilder.md) — A result builder that declaratively specifies a set of resolvers.
