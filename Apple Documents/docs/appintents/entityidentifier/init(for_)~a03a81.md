---
title: "init(for:)"
path: /documentation/appintents/entityidentifier/init(for:)
url: https://developer.apple.com/documentation/appintents/entityidentifier/init(for:)
kind: init
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# init(for:)

*Initializer*

Creates an identifier for the specified entity.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
init<Entity>(for entity: Entity) where Entity : AppEntity
```

## Parameters

- `entity`: The entity for which to create an identifier

## Discussion

For entities adopting [`SyncableEntity`](../syncableentity.md), this initializer extracts the stable ID:

- **Passthrough case**: If the entity’s ID is already stable (like `UUID`), it’s used as both local and stable ID
- **Mapped case**: If the entity’s ID uses [`SyncableEntityIdentifier`](../syncableentityidentifier.md), the stable ID is extracted from the wrapper

The stable ID is used for cross-device entity resolution via Campo session syncing.

## See Also

### Creating an entity identifier

- [`init(for:identifier:)`](init(for_identifier_)~977d7e.md) — Creates an `EntityIdentifier` representing an instance of the specified entity type backed by the specified identifier value.
- [`init(activityIdentifier:)`](init(activityidentifier_)~3e34e3.md)
