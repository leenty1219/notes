---
title: "init(minimumDistance:coordinateSpace3D:)"
path: /documentation/swiftui/draggesture/init(minimumdistance:coordinatespace3d:)
url: https://developer.apple.com/documentation/swiftui/draggesture/init(minimumdistance:coordinatespace3d:)
kind: init
module: SwiftUI
platforms: "visionOS 26.0+"
---

# init(minimumDistance:coordinateSpace3D:)

*Initializer*

Creates a dragging gesture with the minimum dragging distance before the gesture succeeds and the coordinate space of the gesture’s location.

**Availability:** visionOS 26.0+

```swift
@MainActor @preconcurrency init(minimumDistance: CGFloat = 0, coordinateSpace3D: some CoordinateSpace3D)
```

## Parameters

- `minimumDistance`: The minimum dragging distance for the gesture to succeed. Ensure this unit is in the same scale as the provided `CoordinateSpace3D`, the default value is 0 to avoid issues around differing coordinate space scales.
- `coordinateSpace3D`: The coordinate space 3D of the dragging gesture’s location.

## See Also

### Creating a drag gesture

- [`init(minimumDistance:coordinateSpace:inputKinds:)`](init(minimumdistance_coordinatespace_inputkinds_)~ff3005.md) — Creates a dragging gesture with the minimum dragging distance before the gesture succeeds, the coordinate space of the gesture’s location, and the input kinds the gesture recognizes.
- [`minimumDistance`](minimumdistance.md) — The minimum dragging distance before the gesture succeeds.
- [`coordinateSpace`](coordinatespace.md) — The coordinate space in which to receive location values.
- [`init(minimumDistance:coordinateSpace:)`](init(minimumdistance_coordinatespace_)-8ffe5~f2fae4.md) — Creates a dragging gesture with the minimum dragging distance before the gesture succeeds and the coordinate space of the gesture’s location.
- [`init(minimumDistance:coordinateSpace:)`](init(minimumdistance_coordinatespace_)~489f0b.md) — Creates a dragging gesture with the minimum dragging distance before the gesture succeeds and the coordinate space of the gesture’s location.
- [`init(minimumDistance:coordinateSpace:)`](init(minimumdistance_coordinatespace_)-3804h~9e0dd9.md) — Creates a dragging gesture with the minimum dragging distance before the gesture succeeds and the coordinate space of the gesture’s location. *(deprecated)*
