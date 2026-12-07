---
title: "removeAllEntities()"
path: /documentation/appintents/relevantentities/removeallentities()
url: https://developer.apple.com/documentation/appintents/relevantentities/removeallentities()
kind: method
module: App Intents
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# removeAllEntities()

*Instance Method*

Removes all suggested entities across all contexts.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
func removeAllEntities() async throws
```

## Discussion

> **Throws**
>
> An error if the removal fails.

## See Also

### Removing the current donations

- [`removeAllEntities(for:)`](removeallentities(for_)~f585b6.md) — Removes all donated entities for the given context.
- [`removeEntities(_:)`](removeentities(__)~7c8f86.md) — Removes the specified entities across all contexts.
- [`removeEntities(_:from:)`](removeentities(__from_)~9674d2.md) — Removes specific entities from the given context.
