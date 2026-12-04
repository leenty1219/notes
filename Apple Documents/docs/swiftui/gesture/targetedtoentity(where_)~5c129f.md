---
title: "targetedToEntity(where:)"
path: /documentation/swiftui/gesture/targetedtoentity(where:)
url: https://developer.apple.com/documentation/swiftui/gesture/targetedtoentity(where:)
kind: method
module: RealityKit
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 1.0+"
---

# targetedToEntity(where:)

*Instance Method*

Requires this gesture to target an entity that can be found in the results of the query.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 1.0+

```swift
@MainActor @preconcurrency func targetedToEntity(where query: QueryPredicate<Entity>) -> some Gesture<EntityTargetValue<Self.Value>>

```

## Parameters

- `query`: A query to filter which entity the gesture targets.

## Return Value

A `RealityCoordinateSpaceConverting` value containing the original gesture value along with the targeted entity.

## See Also

### Using a gesture with a RealityKit entity

- [`targetedToAnyEntity()`](targetedtoanyentity().md) — Requires this gesture to target an entity.
- [`targetedToEntity(_:)`](targetedtoentity(__)~648ace.md) — Requires this gesture to target an entity or a descendant of entity.
