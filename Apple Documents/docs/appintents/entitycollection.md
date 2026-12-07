---
title: "EntityCollection"
path: /documentation/appintents/entitycollection
url: https://developer.apple.com/documentation/appintents/entitycollection
kind: struct
module: App Intents
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# EntityCollection

*Structure*

An array of entity identifiers that you use to improve the efficiency of operations involving large numbers of entities.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
struct EntityCollection<Entity> where Entity : AppEntity
```

## Mentioned in

- [Defining app entities for your custom data types](defining-app-entities-for-your-custom-data-types.md)
- [Adding parameters to an app intent](adding-parameters-to-an-app-intent.md)

## Overview

Use an `EntityCollection` type to manage large numbers of entities in an app intent or app entity. An entity collection stores the identifier for each entity initially and provides an option to fetch the entire [`AppEntity`](appentity.md) instances later if needed. Storing only the identifiers initially can save memory and speed up operations that don’t require the entire entity instance.

If you need to store the identifiers for multiple entities, use `EntityCollection` as the type of your variable. If you use an `EntityCollection` for a parameter in an app intent, the system doesn’t force the resolution of each identifier to the full [`AppEntity`](appentity.md) instance during parameter resolution. For a parameter that contains hundreds of entities, not resolving each identifier can save time and memory at a potentially critical moment.

The following example shows the use of an `EntityCollection` in an app intent to disable multiple alarms. Because the code to disable the alarms requires only the identifier for each entity, the type stores those values using an entity collection.

```swift
struct DisableAlarmsIntent: AppIntent {
    static var title: LocalizedStringResource = "Disable Alarms"

    @Parameter(title: "Alarms")
    var alarms: EntityCollection<AlarmEntity>

    func perform() async throws -> some IntentResult {
        // Use the identifiers in the database query without hydration.
        try await AlarmService.disable(alarms.identifiers)

        return .result()
    }
}
```

When you need more than just entity identifiers, you can call [`resolvedEntities()`](entitycollection/resolvedentities().md) to generate the [`AppEntity`](appentity.md) instances for each identifier. The method uses your app’s query types to find or create the corresponding entity instances. After retrieving the entities, the entity collection caches those instances for future access.

## Topics

### Initializers

- [`init(entities:)`](entitycollection/init(entities_)~7d9ff6.md) — Creates a new entity identifier collection from entities.
- [`init(identifiers:)`](entitycollection/init(identifiers_)~3d95e0.md) — Creates a new entity identifier collection.

### Instance Properties

- [`count`](entitycollection/count.md) — The number of entity identifiers in this collection.
- [`identifiers`](entitycollection/identifiers.md) — The entity identifiers in the collection.
- [`isEmpty`](entitycollection/isempty.md) — A Boolean value that indicates whether the collection is empty.

### Instance Methods

- [`append(_:)`](entitycollection/append(__)-4ze6w~4869ce.md) — Adds the specified entity identifier to the collection.
- [`append(_:)`](entitycollection/append(__)-yr1u~b5b590.md) — Adds the identifier for the specified entity to the collection.
- [`append(contentsOf:)`](entitycollection/append(contentsof_)-7zah3~2f4826.md) — Adds the identifiers for multiple entities to the collection.
- [`append(contentsOf:)`](entitycollection/append(contentsof_)-8uhpu~2fab40.md) — Adds multiple entity identifiers to the collection.
- [`contains(_:)`](entitycollection/contains(__)-i6hb~a229bc.md) — Returns a Boolean value that indicates whether the collection contains the specified entity identifier.
- [`contains(_:)`](entitycollection/contains(__)-u9sl~a3cef7.md) — Returns a Boolean value that indicates whether the collection contains the identifier for the specified entity.
- [`remove(_:)`](entitycollection/remove(__)-88jpq~6ff8e6.md) — Removes an entity’s identifier from the collection.
- [`remove(_:)`](entitycollection/remove(__)-etqg~b7d38d.md) — Removes the specified entity identifier from the collection.
- [`resolvedEntities()`](entitycollection/resolvedentities().md) — Retrieves and returns the entity instances for each identifier in the collection.

### Type Aliases

- [`EntityCollection.Specification`](entitycollection/specification.md)
- [`EntityCollection.UnwrappedType`](entitycollection/unwrappedtype.md)
- [`EntityCollection.ValueType`](entitycollection/valuetype.md)

### Type Properties

- [`defaultResolverSpecification`](entitycollection/defaultresolverspecification.md)

## Relationships

### Conforms To

- [`Collection`](../swift/collection.md) — A sequence whose elements can be traversed multiple times, nondestructively, and accessed by an indexed subscript.
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`ExpressibleByArrayLiteral`](../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`Sequence`](../swift/sequence.md) — A type that provides sequential, iterated access to its elements.
