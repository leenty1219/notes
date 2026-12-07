---
title: "UniqueAppEntityProvider"
path: /documentation/appintents/uniqueappentityprovider
url: https://developer.apple.com/documentation/appintents/uniqueappentityprovider
kind: struct
module: App Intents
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# UniqueAppEntityProvider

*Structure*

A simplified query type conforming to `UniqueAppEntityQuery`.  Use this as the value of the `defaultQuery` of an entity conforming to `UniqueAppEntity`.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
struct UniqueAppEntityProvider<Entity> where Entity : UniqueAppEntity
```

## Topics

### Initializers

- [`init(_:)`](uniqueappentityprovider/init(__)~00a2b9.md)

## Relationships

### Conforms To

- [`DynamicOptionsProvider`](dynamicoptionsprovider.md) — An interface for providing a dynamic list of options for a parameter of your app intent.
- [`EntityQuery`](entityquery.md) — An interface for locating app entity instances by identifier.
- [`EnumerableEntityQuery`](enumerableentityquery.md) — An interface you use to provide a short list of entities that are relatively small in size.
- [`PersistentlyIdentifiable`](persistentlyidentifiable.md) — Defines a string that uniquely identifies a type. This is useful for maintaining the identity of a type, even when its type name is changed.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`UniqueAppEntityQuery`](uniqueappentityquery.md) — A query designed for only returning a single possible value, provided by `uniqueEntity`. Protocol extensions will provide the other required query methods based on that.

## See Also

### Unique entity queries

- [`UniqueAppEntityQuery`](uniqueappentityquery.md) — A query designed for only returning a single possible value, provided by `uniqueEntity`. Protocol extensions will provide the other required query methods based on that.
