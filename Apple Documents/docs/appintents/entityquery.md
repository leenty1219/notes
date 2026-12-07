---
title: "EntityQuery"
path: /documentation/appintents/entityquery
url: https://developer.apple.com/documentation/appintents/entityquery
kind: protocol
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# EntityQuery

*Protocol*

An interface for locating app entity instances by identifier.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
protocol EntityQuery : DynamicOptionsProvider, PersistentlyIdentifiable, Sendable
```

## Mentioned in

- [Defining app entities for your custom data types](defining-app-entities-for-your-custom-data-types.md)

## Overview

An entity query defines how Apple Intelligence, Siri, and the Shortcuts app retrieve instances of a specific [`AppEntity`](appentity.md) type, and implements the lookup logic. To let Siri and Shortcuts retrieve `AppEntity` instances, create a type that conforms to [`EntityQuery`](entityquery.md).

### Resolve entities by identifier

In some scenarios, Apple Intelligence already knows exactly which entity the person is referring to, and needs to retrieve the actual entity instance given its unique identifier.

To support this retrieval method, implement [`entities(for:)`](entityquery/entities(for_)~d603bb.md), which, given an array of [`AppEntity`](appentity.md) identifiers, returns corresponding entity instances. In your `entities(for:)` implementation, first look up whether the instance already exists in memory. If the instance doesn’t exist, make asynchronous calls — for example, retrieving from disk or a backend service. If the entity for a provided identifier is no longer available, omit it from the returned array.

```swift
struct MyPhotoQuery: EntityQuery {
    func entities(for identifiers: [UUID]) async throws -> [MyPhoto] {
        myPhotoStore.filter { identifiers.contains($0.id) }
    }
}
```

## Topics

### Creating a query

- [`init()`](entityquery/init().md)

### Searching for entities

- [`entities(for:)`](entityquery/entities(for_)~d603bb.md) — Retrieves instances by identifier.
- [`Entity`](entityquery/entity.md) — The entity type that this query knows how to resolve.

### Suggesting entities

- [`suggestedEntities()`](entityquery/suggestedentities().md) — Returns the initial results to display when the system presents options backed by this query.

### Associated Types

- [`Result`](entityquery/result.md)

### Instance Methods

- [`displayRepresentations(for:)`](entityquery/displayrepresentations(for_)~c5710b.md) — Returns display representations by identifier.

### Type Aliases

- [`EntityQuery.ExecutionTargets`](entityquery/executiontargets.md)

### Type Properties

- [`allowedExecutionTargets`](entityquery/allowedexecutiontargets.md) — A set of targets that can run this query.

## Relationships

### Inherits From

- [`DynamicOptionsProvider`](dynamicoptionsprovider.md) — An interface for providing a dynamic list of options for a parameter of your app intent.
- [`PersistentlyIdentifiable`](persistentlyidentifiable.md) — Defines a string that uniquely identifies a type. This is useful for maintaining the identity of a type, even when its type name is changed.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

### Inherited By

- [`EntityPropertyQuery`](entitypropertyquery.md) — An interface for locating entities by matching values against one or more of their properties.
- [`EntityStringQuery`](entitystringquery.md) — An interface that locates entities using arbitrary string input.
- [`EnumerableEntityQuery`](enumerableentityquery.md) — An interface you use to provide a short list of entities that are relatively small in size.
- [`IndexedEntityQuery`](indexedentityquery.md) — An interface that adds Spotlight reindexing support to your entity query.
- [`UniqueAppEntityQuery`](uniqueappentityquery.md) — A query designed for only returning a single possible value, provided by `uniqueEntity`. Protocol extensions will provide the other required query methods based on that.

### Conforming Types

- [`UniqueAppEntityProvider`](uniqueappentityprovider.md) — A simplified query type conforming to `UniqueAppEntityQuery`.  Use this as the value of the `defaultQuery` of an entity conforming to `UniqueAppEntity`.

## See Also

### Identifier-based queries

- [`IndexedEntityQuery`](indexedentityquery.md) — An interface that adds Spotlight reindexing support to your entity query.
- [`EnumerableEntityQuery`](enumerableentityquery.md) — An interface you use to provide a short list of entities that are relatively small in size.
