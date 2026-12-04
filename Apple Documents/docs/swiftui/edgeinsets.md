---
title: "EdgeInsets"
path: /documentation/swiftui/edgeinsets
url: https://developer.apple.com/documentation/swiftui/edgeinsets
kind: struct
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# EdgeInsets

*Structure*

The inset distances for the sides of a rectangle.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
@frozen struct EdgeInsets
```

## Topics

### Getting edge insets

- [`top`](edgeinsets/top.md)
- [`bottom`](edgeinsets/bottom.md)
- [`leading`](edgeinsets/leading.md)
- [`trailing`](edgeinsets/trailing.md)

### Creating an edge inset

- [`init()`](edgeinsets/init().md)
- [`init(top:leading:bottom:trailing:)`](edgeinsets/init(top_leading_bottom_trailing_)~fc74b5.md)
- [`init(_:)`](edgeinsets/init(__)~00a2b9.md) — Creates a 2D `EdgeInsets` from an `EdgeInsets3D`, dropping its `front` and `back` values.

### Instance Methods

- [`inset(by:edges:)`](edgeinsets/inset(by_edges_)~b65b10.md) — Returns an inset that has been modified by the corner sizes in the specified edges. When two corner insets diverge in their values for the specified edge, the maximum inset value will be used. For example, when the top edge is specified,...

## Relationships

### Conforms To

- [`Animatable`](animatable.md) — A type that describes how to animate a property of a view.
- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Accessing edges, regions, and layouts

- [`Edge`](edge.md) — An enumeration to indicate one edge of a rectangle.
- [`Edge3D`](edge3d.md) — An edge or face of a 3D volume.
- [`HorizontalEdge`](horizontaledge.md) — An edge on the horizontal axis.
- [`VerticalEdge`](verticaledge.md) — An edge on the vertical axis.
- [`EdgeInsets3D`](edgeinsets3d.md) — The inset distances for the faces of a 3D volume.
