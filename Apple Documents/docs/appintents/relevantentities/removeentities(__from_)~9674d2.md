---
title: "removeEntities(_:from:)"
path: /documentation/appintents/relevantentities/removeentities(_:from:)
url: https://developer.apple.com/documentation/appintents/relevantentities/removeentities(_:from:)
kind: method
module: App Intents
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# removeEntities(_:from:)

*Instance Method*

Removes specific entities from the given context.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
func removeEntities(_ entities: [any AppEntity], from context: AppEntityContext) async throws
```

## Parameters

- `entities`: The entities to remove.
- `context`: The context from which to remove the entities.

## Discussion

> **Throws**
>
> An error if the removal fails.

## See Also

### Removing the current donations

- [`removeAllEntities()`](removeallentities().md) — Removes all suggested entities across all contexts.
- [`removeAllEntities(for:)`](removeallentities(for_)~f585b6.md) — Removes all donated entities for the given context.
- [`removeEntities(_:)`](removeentities(__)~7c8f86.md) — Removes the specified entities across all contexts.
