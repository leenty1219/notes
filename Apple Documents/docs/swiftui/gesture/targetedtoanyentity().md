---
title: "targetedToAnyEntity()"
path: /documentation/swiftui/gesture/targetedtoanyentity()
url: https://developer.apple.com/documentation/swiftui/gesture/targetedtoanyentity()
kind: method
module: RealityKit
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 1.0+"
---

# targetedToAnyEntity()

*Instance Method*

Requires this gesture to target an entity.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 1.0+

```swift
@MainActor @preconcurrency func targetedToAnyEntity() -> some Gesture<EntityTargetValue<Self.Value>>

```

## Return Value

A `RealityCoordinateSpaceConvertible`value containing the original gesture value along with the targeted entity.

## See Also

### Using a gesture with a RealityKit entity

- [`targetedToEntity(_:)`](targetedtoentity(__)~648ace.md) — Requires this gesture to target an entity or a descendant of entity.
- [`targetedToEntity(where:)`](targetedtoentity(where_)~5c129f.md) — Requires this gesture to target an entity that can be found in the results of the query.
