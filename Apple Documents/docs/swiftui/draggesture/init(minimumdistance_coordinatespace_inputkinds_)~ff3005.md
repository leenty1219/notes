---
title: "init(minimumDistance:coordinateSpace:inputKinds:)"
path: /documentation/swiftui/draggesture/init(minimumdistance:coordinatespace:inputkinds:)
url: https://developer.apple.com/documentation/swiftui/draggesture/init(minimumdistance:coordinatespace:inputkinds:)
kind: init
module: SwiftUI
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# init(minimumDistance:coordinateSpace:inputKinds:)

*Initializer*

Creates a dragging gesture with the minimum dragging distance before the gesture succeeds, the coordinate space of the gesture’s location, and the input kinds the gesture recognizes.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
@MainActor @preconcurrency init(minimumDistance: CGFloat = 10, coordinateSpace: some CoordinateSpaceProtocol = .local, inputKinds: GestureInputKinds = .all)
```

## Parameters

- `minimumDistance`: The minimum distance a person needs to drag before the drag gesture begins.
- `coordinateSpace`: The coordinate space of the dragging gesture’s location.
- `inputKinds`: A set of input kinds that this gesture recognizes. If not specified, the gesture will recognize all applicable input kinds that a person can use to perform it.

## See Also

### Creating a drag gesture

- [`init(minimumDistance:coordinateSpace3D:)`](init(minimumdistance_coordinatespace3d_)~633332.md) — Creates a dragging gesture with the minimum dragging distance before the gesture succeeds and the coordinate space of the gesture’s location.
- [`minimumDistance`](minimumdistance.md) — The minimum dragging distance before the gesture succeeds.
- [`coordinateSpace`](coordinatespace.md) — The coordinate space in which to receive location values.
- [`init(minimumDistance:coordinateSpace:)`](init(minimumdistance_coordinatespace_)-8ffe5~f2fae4.md) — Creates a dragging gesture with the minimum dragging distance before the gesture succeeds and the coordinate space of the gesture’s location.
- [`init(minimumDistance:coordinateSpace:)`](init(minimumdistance_coordinatespace_)~489f0b.md) — Creates a dragging gesture with the minimum dragging distance before the gesture succeeds and the coordinate space of the gesture’s location.
- [`init(minimumDistance:coordinateSpace:)`](init(minimumdistance_coordinatespace_)-3804h~9e0dd9.md) — Creates a dragging gesture with the minimum dragging distance before the gesture succeeds and the coordinate space of the gesture’s location. *(deprecated)*
