---
title: "removeAllEntities(for:)"
path: /documentation/appintents/relevantentities/removeallentities(for:)
url: https://developer.apple.com/documentation/appintents/relevantentities/removeallentities(for:)
kind: method
module: App Intents
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# removeAllEntities(for:)

*Instance Method*

Removes all donated entities for the given context.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
func removeAllEntities(for context: AppEntityContext) async throws
```

## Parameters

- `context`: The context whose donated entities should be removed.

## Discussion

> **Throws**
>
> An error if the removal fails.

## See Also

### Removing the current donations

- [`removeAllEntities()`](removeallentities().md) — Removes all suggested entities across all contexts.
- [`removeEntities(_:)`](removeentities(__)~7c8f86.md) — Removes the specified entities across all contexts.
- [`removeEntities(_:from:)`](removeentities(__from_)~9674d2.md) — Removes specific entities from the given context.
