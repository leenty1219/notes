---
title: "EdgeInsets3D"
path: /documentation/swiftui/edgeinsets3d
url: https://developer.apple.com/documentation/swiftui/edgeinsets3d
kind: struct
module: SwiftUI
platforms: "visionOS 1.0+"
---

# EdgeInsets3D

*Structure*

The inset distances for the faces of a 3D volume.

**Availability:** visionOS 1.0+

```swift
@frozen struct EdgeInsets3D
```

## Topics

### Getting edge insets

- [`top`](edgeinsets3d/top.md) — The inset distance along the top face of a 3D volume.
- [`bottom`](edgeinsets3d/bottom.md) — The inset distance along the bottom face of a 3D volume.
- [`leading`](edgeinsets3d/leading.md) — The inset distance along the leading face of a 3D volume.
- [`trailing`](edgeinsets3d/trailing.md) — The inset distance along the top trailing of a 3D volume.
- [`front`](edgeinsets3d/front.md) — The inset distance along the top front of a 3D volume.
- [`back`](edgeinsets3d/back.md) — The inset distance along the top back of a 3D volume.

### Creating an edge inset

- [`init(horizontal:vertical:depth:)`](edgeinsets3d/init(horizontal_vertical_depth_)~90b608.md) — Creates an `EdgeInsets3D` value with values provided for each axis.
- [`init(top:leading:bottom:trailing:front:back:)`](edgeinsets3d/init(top_leading_bottom_trailing_front_back_)~93088e.md) — Creates an `EdgeInsets3D` value with values provided for each face.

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
- [`EdgeInsets`](edgeinsets.md) — The inset distances for the sides of a rectangle.
