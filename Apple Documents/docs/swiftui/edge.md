---
title: "Edge"
path: /documentation/swiftui/edge
url: https://developer.apple.com/documentation/swiftui/edge
kind: enum
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# Edge

*Enumeration*

An enumeration to indicate one edge of a rectangle.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
@frozen enum Edge
```

## Topics

### Getting the edges

- [`Edge.top`](edge/top.md)
- [`Edge.bottom`](edge/bottom.md)
- [`Edge.leading`](edge/leading.md)
- [`Edge.trailing`](edge/trailing.md)

### Creating an edge

- [`init(_:)`](edge/init(__)~00a2b9.md) — Converts a 3D edge to a 2D edge, if possible.

### Accessing sets of edges

- [`Edge.Set`](edge/set.md) — An efficient set of edges.

### Enumerations

- [`Edge.Corner`](edge/corner.md) — An enumeration to indicate one corner of a rectangle.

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

- [`Edge3D`](edge3d.md) — An edge or face of a 3D volume.
- [`HorizontalEdge`](horizontaledge.md) — An edge on the horizontal axis.
- [`VerticalEdge`](verticaledge.md) — An edge on the vertical axis.
- [`EdgeInsets`](edgeinsets.md) — The inset distances for the sides of a rectangle.
- [`EdgeInsets3D`](edgeinsets3d.md) — The inset distances for the faces of a 3D volume.
