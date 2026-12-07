---
title: "init(minimumDistance:coordinateSpace:)"
path: /documentation/swiftui/draggesture/init(minimumdistance:coordinatespace:)-3804h
url: https://developer.apple.com/documentation/swiftui/draggesture/init(minimumdistance:coordinatespace:)-3804h
kind: init
module: SwiftUI
platforms: "iOS 13.0+ (deprecated 27.2), iPadOS 13.0+ (deprecated 27.2), Mac Catalyst 13.0+ (deprecated 27.2), macOS 10.15+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 6.0+ (deprecated 27.2)"
---

# init(minimumDistance:coordinateSpace:)

*Initializer*

Creates a dragging gesture with the minimum dragging distance before the gesture succeeds and the coordinate space of the gesture’s location.

**Availability:** iOS 13.0+ (deprecated 27.2), iPadOS 13.0+ (deprecated 27.2), Mac Catalyst 13.0+ (deprecated 27.2), macOS 10.15+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 6.0+ (deprecated 27.2)

```swift
@MainActor @preconcurrency init(minimumDistance: CGFloat = 10, coordinateSpace: CoordinateSpace = .local)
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
- [`init(minimumDistance:coordinateSpace:)`](init(minimumdistance_coordinatespace_)-8ffe5~f2fae4.md) — Creates a dragging gesture with the minimum dragging distance before the gesture succeeds and the coordinate space of the gesture’s location.
- [`init(minimumDistance:coordinateSpace:)`](init(minimumdistance_coordinatespace_)~489f0b.md) — Creates a dragging gesture with the minimum dragging distance before the gesture succeeds and the coordinate space of the gesture’s location.
