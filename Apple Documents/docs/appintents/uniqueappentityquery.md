---
title: "UniqueAppEntityQuery"
path: /documentation/appintents/uniqueappentityquery
url: https://developer.apple.com/documentation/appintents/uniqueappentityquery
kind: protocol
module: App Intents
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# UniqueAppEntityQuery

*Protocol*

A query designed for only returning a single possible value, provided by `uniqueEntity`. Protocol extensions will provide the other required query methods based on that.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
protocol UniqueAppEntityQuery : EnumerableEntityQuery where Self.Entity : UniqueAppEntity
```

## Topics

### Associated Types

- [`Unique`](uniqueappentityquery/unique.md)

### Instance Methods

- [`uniqueEntity()`](uniqueappentityquery/uniqueentity().md)

## Relationships

### Inherits From

- [`DynamicOptionsProvider`](dynamicoptionsprovider.md) — An interface for providing a dynamic list of options for a parameter of your app intent.
- [`EntityQuery`](entityquery.md) — An interface for locating app entity instances by identifier.
- [`EnumerableEntityQuery`](enumerableentityquery.md) — An interface you use to provide a short list of entities that are relatively small in size.
- [`PersistentlyIdentifiable`](persistentlyidentifiable.md) — Defines a string that uniquely identifies a type. This is useful for maintaining the identity of a type, even when its type name is changed.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

### Conforming Types

- [`UniqueAppEntityProvider`](uniqueappentityprovider.md) — A simplified query type conforming to `UniqueAppEntityQuery`.  Use this as the value of the `defaultQuery` of an entity conforming to `UniqueAppEntity`.

## See Also

### Unique entity queries

- [`UniqueAppEntityProvider`](uniqueappentityprovider.md) — A simplified query type conforming to `UniqueAppEntityQuery`.  Use this as the value of the `defaultQuery` of an entity conforming to `UniqueAppEntity`.
