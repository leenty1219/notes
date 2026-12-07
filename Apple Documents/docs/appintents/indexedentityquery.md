---
title: "IndexedEntityQuery"
path: /documentation/appintents/indexedentityquery
url: https://developer.apple.com/documentation/appintents/indexedentityquery
kind: protocol
module: App Intents
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+"
---

# IndexedEntityQuery

*Protocol*

An interface that adds Spotlight reindexing support to your entity query.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+

```swift
protocol IndexedEntityQuery : EntityQuery where Self.Entity : IndexedEntity
```

## Mentioned in

- [Making app entities available in Spotlight](making-app-entities-available-in-spotlight.md)
- [Defining app entities for your custom data types](defining-app-entities-for-your-custom-data-types.md)

## Overview

Adopt this protocol in query types for app entities that you donate to your app’s Spotlight index using the [`indexAppEntities(_:priority:)`](../corespotlight/cssearchableindex/indexappentities(__priority_)~4a09a2.md) method. When the system encounters an issue with an app’s index, it can ask that app to reindex its content. During reindexing, the system calls the methods of this protocol if your query type supports the protocol. If your type doesn’t support the protocol, Spotlight continues to ask your app’s [`CSSearchableIndexDelegate`](../corespotlight/cssearchableindexdelegate.md) object to reindex any content. Similarly, if you donated an entity by associating it with a [`CSSearchableItem`](../corespotlight/cssearchableitem.md) type, Spotlight uses your [`CSSearchableIndexDelegate`](../corespotlight/cssearchableindexdelegate.md) object.

Implement the methods of this protocol and use them to retrieve the specified entities and donate them again to Spotlight. The following example shows the implementation of this protocol for a photos app. The methods fetch the requested app entities and donate them again using the app’s preferred searchable index.

```swift
struct PhotoQuery: IndexedEntityQuery {
    func reindexEntities(for identifiers: [PhotoEntity.ID], indexDescription: CSSearchableIndexDescription) async throws {
        let photos = try await photoStore.fetch(ids: identifiers)
        try await CSSearchableIndex(name: “MyPhotosApp”).indexAppEntities(photos)
    }

    func reindexAllEntities(indexDescription: CSSearchableIndexDescription) async throws {
        let allPhotos = try await photoStore.fetchAll()
        try await CSSearchableIndex(name: “MyPhotosApp”).indexAppEntities(allPhotos)
    }
}
```

For more information about indexing your app entites, see [Making app entities available in Spotlight](making-app-entities-available-in-spotlight.md).

## Topics

### Instance Methods

- [`reindexAllEntities(indexDescription:)`](indexedentityquery/reindexallentities(indexdescription_)~134fc3.md) — Reindexes all entities in the app index with the specified characteristics.
- [`reindexEntities(for:indexDescription:)`](indexedentityquery/reindexentities(for_indexdescription_)~ee4707.md) — Reindexes a specific subset of app entities within an index.

## Relationships

### Inherits From

- [`DynamicOptionsProvider`](dynamicoptionsprovider.md) — An interface for providing a dynamic list of options for a parameter of your app intent.
- [`EntityQuery`](entityquery.md) — An interface for locating app entity instances by identifier.
- [`PersistentlyIdentifiable`](persistentlyidentifiable.md) — Defines a string that uniquely identifies a type. This is useful for maintaining the identity of a type, even when its type name is changed.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Spotlight support

- [`IndexedEntity`](indexedentity.md) — An interface that allows you to include an entity in your app’s Spotlight index.
