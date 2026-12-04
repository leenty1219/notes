---
title: "deleteAppEntities(identifiedBy:ofType:)"
path: /documentation/corespotlight/cssearchableindex/deleteappentities(identifiedby:oftype:)
url: https://developer.apple.com/documentation/corespotlight/cssearchableindex/deleteappentities(identifiedby:oftype:)
kind: method
module: Core Spotlight
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+"
---

# deleteAppEntities(identifiedBy:ofType:)

*Instance Method*

Deletes entities with the specified identifiers and type from the current index.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+

```swift
func deleteAppEntities<Entity>(identifiedBy identifiers: [Entity.ID], ofType type: Entity.Type) async throws where Entity : IndexedEntity
```

## Parameters

- `identifiers`: The IDs of the entities you want to delete. Get the identifier value of an entity from its [`id`](../../swift/identifiable/id-8t2ws.md) property.
- `type`: One of your app’s entity types. For example, specify `MyEntity.Type` to delete entities with the `MyEntity` type in the index.

## Discussion

Use this method to remove only the specified entities from the current index. You might call this method as a precursor to indexing a new set of entity objects. To remove all entities of the specified type, call the [`deleteAppEntities(ofType:)`](deleteappentities(oftype_)~362a7d.md) method instead.

## See Also

### Indexing app entities

- [`indexAppEntities(_:priority:)`](indexappentities(__priority_)~4a09a2.md) — Indexes one or more app entities and assigns an optional priority to them.
- [`deleteAppEntities(ofType:)`](deleteappentities(oftype_)~362a7d.md) — Deletes all app entities of the specified type from the current index.
