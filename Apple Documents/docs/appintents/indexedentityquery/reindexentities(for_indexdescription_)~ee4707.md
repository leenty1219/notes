---
title: "reindexEntities(for:indexDescription:)"
path: /documentation/appintents/indexedentityquery/reindexentities(for:indexdescription:)
url: https://developer.apple.com/documentation/appintents/indexedentityquery/reindexentities(for:indexdescription:)
kind: method
module: App Intents
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+"
---

# reindexEntities(for:indexDescription:)

*Instance Method*

Reindexes a specific subset of app entities within an index.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+

```swift
func reindexEntities(for identifiers: [Self.Entity.ID], indexDescription: CSSearchableIndexDescription) async throws
```

## Parameters

- `identifiers`: The identifiers of app entities to reindex. Use these identifiers to fetch the entities from your app’s data store.
- `indexDescription`: An object that describes the characteristics of the searchable index. Use the information in this type to determine which of your app’s [`CSSearchableIndex`](../../corespotlight/cssearchableindex.md) instances to update.

## Discussion

The system calls this method when it needs you to reindex only some of the app entities in one of your app’s searchable indexes. In your implementation of this method, use the `identifiers` parameter to fetch the app entities again and donate them to the index.
