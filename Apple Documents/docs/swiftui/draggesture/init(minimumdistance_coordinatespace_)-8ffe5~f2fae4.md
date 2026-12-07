---
title: "init(minimumDistance:coordinateSpace:)"
path: /documentation/swiftui/draggesture/init(minimumdistance:coordinatespace:)-8ffe5
url: https://developer.apple.com/documentation/swiftui/draggesture/init(minimumdistance:coordinatespace:)-8ffe5
kind: init
module: SwiftUI
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+, watchOS 10.0+"
---

# init(minimumDistance:coordinateSpace:)

*Initializer*

Creates a dragging gesture with the minimum dragging distance before the gesture succeeds and the coordinate space of the gesture’s location.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+, watchOS 10.0+

```swift
@MainActor @preconcurrency init(minimumDistance: CGFloat = 10, coordinateSpace: some CoordinateSpaceProtocol = .local)
```

## Parameters

- `minimumDistance`: The minimum dragging distance for the gesture to succeed.
- `coordinateSpace`: The coordinate space of the dragging gesture’s location.

## See Also

### Creating a drag gesture

- [`init(minimumDistance:coordinateSpace3D:)`](init(minimumdistance_coordinatespace3d_)~633332.md) — Creates a dragging gesture with the minimum dragging distance before the gesture succeeds and the coordinate space of the gesture’s location.
- [`init(minimumDistance:coordinateSpace:inputKinds:)`](init(minimumdistance_coordinatespace_inputkinds_)~ff3005.md) — Creates a dragging gesture with the minimum dragging distance before the gesture succeeds, the coordinate space of the gesture’s location, and the input kinds the gesture recognizes.
- [`minimumDistance`](minimumdistance.md) — The minimum dragging distance before the gesture succeeds.
- [`coordinateSpace`](coordinatespace.md) — The coordinate space in which to receive location values.
- [`init(minimumDistance:coordinateSpace:)`](init(minimumdistance_coordinatespace_)~489f0b.md) — Creates a dragging gesture with the minimum dragging distance before the gesture succeeds and the coordinate space of the gesture’s location.
- [`init(minimumDistance:coordinateSpace:)`](init(minimumdistance_coordinatespace_)-3804h~9e0dd9.md) — Creates a dragging gesture with the minimum dragging distance before the gesture succeeds and the coordinate space of the gesture’s location. *(deprecated)*
