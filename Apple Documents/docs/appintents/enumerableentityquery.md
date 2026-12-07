---
title: "EnumerableEntityQuery"
path: /documentation/appintents/enumerableentityquery
url: https://developer.apple.com/documentation/appintents/enumerableentityquery
kind: protocol
module: App Intents
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# EnumerableEntityQuery

*Protocol*

An interface you use to provide a short list of entities that are relatively small in size.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
protocol EnumerableEntityQuery : EntityQuery
```

## Overview

By implementing an `EnumerableEntityQuery`, you enable the Shortcuts app to generate a Find action and do filtering automatically. Use it in cases where the count of entities is relatively small, and their size in memory is limited. For situations where there may be many thousands of entities, or where individual entities may become large in memory usage, use [`EntityPropertyQuery`](entitypropertyquery.md) to allow better performance by fetching only the entities matching the criteria from your model.

## Topics

### Instance Methods

- [`allEntities()`](enumerableentityquery/allentities().md) — Returns all available results.

### Type Properties

- [`findIntentDescription`](enumerableentityquery/findintentdescription.md) — Defines how the generated ‘Find’ Shortcuts action of this query type is displayed to the user.

## Relationships

### Inherits From

- [`DynamicOptionsProvider`](dynamicoptionsprovider.md) — An interface for providing a dynamic list of options for a parameter of your app intent.
- [`EntityQuery`](entityquery.md) — An interface for locating app entity instances by identifier.
- [`PersistentlyIdentifiable`](persistentlyidentifiable.md) — Defines a string that uniquely identifies a type. This is useful for maintaining the identity of a type, even when its type name is changed.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

### Inherited By

- [`UniqueAppEntityQuery`](uniqueappentityquery.md) — A query designed for only returning a single possible value, provided by `uniqueEntity`. Protocol extensions will provide the other required query methods based on that.

### Conforming Types

- [`UniqueAppEntityProvider`](uniqueappentityprovider.md) — A simplified query type conforming to `UniqueAppEntityQuery`.  Use this as the value of the `defaultQuery` of an entity conforming to `UniqueAppEntity`.

## See Also

### Identifier-based queries

- [`EntityQuery`](entityquery.md) — An interface for locating app entity instances by identifier.
- [`IndexedEntityQuery`](indexedentityquery.md) — An interface that adds Spotlight reindexing support to your entity query.
