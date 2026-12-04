---
title: "removeEntities(_:)"
path: /documentation/appintents/relevantentities/removeentities(_:)
url: https://developer.apple.com/documentation/appintents/relevantentities/removeentities(_:)
kind: method
module: App Intents
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# removeEntities(_:)

*Instance Method*

Removes the specified entities across all contexts.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
func removeEntities(_ entities: [any AppEntity]) async throws
```

## Parameters

- `entities`: The entities to remove from all contexts.

## Discussion

> **Throws**
>
> An error if the removal fails.

## See Also

### Removing the current donations

- [`removeAllEntities()`](removeallentities().md) — Removes all suggested entities across all contexts.
- [`removeAllEntities(for:)`](removeallentities(for_)~f585b6.md) — Removes all donated entities for the given context.
- [`removeEntities(_:from:)`](removeentities(__from_)~9674d2.md) — Removes specific entities from the given context.
