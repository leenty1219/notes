---
title: "entities(for:)"
path: /documentation/appintents/entityquery/entities(for:)
url: https://developer.apple.com/documentation/appintents/entityquery/entities(for:)
kind: method
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# entities(for:)

*Instance Method*

Retrieves instances by identifier.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
func entities(for identifiers: [Self.Entity.ID]) async throws -> [Self.Entity]
```

## Parameters

- `identifiers`: An array of entity identifiers.

## Mentioned in

- [Defining app entities for your custom data types](../defining-app-entities-for-your-custom-data-types.md)

## Discussion

The system skips identifiers that have no matching entity, so the returned array can have fewer entries than the supplied identifiers.

## Default Implementations

### EntityQuery Implementations

- [`entities(for:)`](entities(for_)-luma~448550.md)

## See Also

### Searching for entities

- [`Entity`](entity.md) — The entity type that this query knows how to resolve.
