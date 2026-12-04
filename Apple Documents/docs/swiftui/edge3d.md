---
title: "Edge3D"
path: /documentation/swiftui/edge3d
url: https://developer.apple.com/documentation/swiftui/edge3d
kind: enum
module: SwiftUI
platforms: "visionOS 1.0+"
---

# Edge3D

*Enumeration*

An edge or face of a 3D volume.

**Availability:** visionOS 1.0+

```swift
@frozen enum Edge3D
```

## Topics

### Getting the edges

- [`Edge3D.top`](edge3d/top.md)
- [`Edge3D.bottom`](edge3d/bottom.md)
- [`Edge3D.leading`](edge3d/leading.md)
- [`Edge3D.trailing`](edge3d/trailing.md)
- [`Edge3D.front`](edge3d/front.md)
- [`Edge3D.back`](edge3d/back.md)

### Creating an edge

- [`init(_:)`](edge3d/init(__)~00a2b9.md)

### Accessing sets of edges

- [`Edge3D.Set`](edge3d/set.md) — An efficient set of 3D edges.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`CaseIterable`](../swift/caseiterable.md) — A type that provides a collection of all of its values.
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Accessing edges, regions, and layouts

- [`Edge`](edge.md) — An enumeration to indicate one edge of a rectangle.
- [`HorizontalEdge`](horizontaledge.md) — An edge on the horizontal axis.
- [`VerticalEdge`](verticaledge.md) — An edge on the vertical axis.
- [`EdgeInsets`](edgeinsets.md) — The inset distances for the sides of a rectangle.
- [`EdgeInsets3D`](edgeinsets3d.md) — The inset distances for the faces of a 3D volume.
