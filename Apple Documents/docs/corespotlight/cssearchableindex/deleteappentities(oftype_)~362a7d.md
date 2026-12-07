---
title: "deleteAppEntities(ofType:)"
path: /documentation/corespotlight/cssearchableindex/deleteappentities(oftype:)
url: https://developer.apple.com/documentation/corespotlight/cssearchableindex/deleteappentities(oftype:)
kind: method
module: Core Spotlight
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+"
---

# deleteAppEntities(ofType:)

*Instance Method*

Deletes all app entities of the specified type from the current index.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+

```swift
func deleteAppEntities<Entity>(ofType entityType: Entity.Type) async throws where Entity : IndexedEntity
```

## Parameters

- `entityType`: One of your app’s entity types. For example, specify `MyEntity.Type` to delete all instances of `MyEntity` you added to the index.

## Discussion

This method removes all entities of the specified type from the app’s indexes. You might call this method as a precursor to indexing a new set of entity objects.

## See Also

### Indexing app entities

- [`indexAppEntities(_:priority:)`](indexappentities(__priority_)~4a09a2.md) — Indexes one or more app entities and assigns an optional priority to them.
- [`deleteAppEntities(identifiedBy:ofType:)`](deleteappentities(identifiedby_oftype_)~cdb9a7.md) — Deletes entities with the specified identifiers and type from the current index.
