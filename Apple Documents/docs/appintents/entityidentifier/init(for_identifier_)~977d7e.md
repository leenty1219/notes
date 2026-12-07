---
title: "init(for:identifier:)"
path: /documentation/appintents/entityidentifier/init(for:identifier:)
url: https://developer.apple.com/documentation/appintents/entityidentifier/init(for:identifier:)
kind: init
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# init(for:identifier:)

*Initializer*

Creates an `EntityIdentifier` representing an instance of the specified entity type backed by the specified identifier value.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
init<Entity>(for entityType: Entity.Type, identifier: Entity.ID) where Entity : AppEntity
```

## Parameters

- `entityType`: The type of the entity
- `identifier`: The identifier value for the entity

## Discussion

For entity types adopting [`SyncableEntity`](../syncableentity.md), this initializer extracts the stable ID:

- **Passthrough case**: If the ID is already stable (like [`UUID`](../../foundation/uuid.md)), it’s used as both local and stable ID
- **Mapped case**: If the ID uses [`SyncableEntityIdentifier`](../syncableentityidentifier.md), the stable ID is extracted from the wrapper

## See Also

### Creating an entity identifier

- [`init(for:)`](init(for_)~a03a81.md) — Creates an identifier for the specified entity.
- [`init(activityIdentifier:)`](init(activityidentifier_)~3e34e3.md)
