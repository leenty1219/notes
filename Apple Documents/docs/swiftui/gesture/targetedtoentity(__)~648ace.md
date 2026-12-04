---
title: "targetedToEntity(_:)"
path: /documentation/swiftui/gesture/targetedtoentity(_:)
url: https://developer.apple.com/documentation/swiftui/gesture/targetedtoentity(_:)
kind: method
module: RealityKit
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 1.0+"
---

# targetedToEntity(_:)

*Instance Method*

Requires this gesture to target an entity or a descendant of entity.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 1.0+

```swift
@MainActor @preconcurrency func targetedToEntity(_ entity: Entity) -> some Gesture<EntityTargetValue<Self.Value>>

```

## Parameters

- `entity`: The entity the gesture targets.

## Return Value

A `RealityCoordinateSpaceConverting` value containing the original gesture value along with the targeted entity.

## See Also

### Using a gesture with a RealityKit entity

- [`targetedToAnyEntity()`](targetedtoanyentity().md) — Requires this gesture to target an entity.
- [`targetedToEntity(where:)`](targetedtoentity(where_)~5c129f.md) — Requires this gesture to target an entity that can be found in the results of the query.
