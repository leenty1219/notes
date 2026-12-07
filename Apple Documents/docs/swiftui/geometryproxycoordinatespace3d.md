---
title: "GeometryProxyCoordinateSpace3D"
path: /documentation/swiftui/geometryproxycoordinatespace3d
url: https://developer.apple.com/documentation/swiftui/geometryproxycoordinatespace3d
kind: struct
module: SwiftUI
platforms: "visionOS 26.0+"
---

# GeometryProxyCoordinateSpace3D

*Structure*

A representation of a `GeometryProxy3D` which can be used for `CoordinateSpace3D` based conversions.

**Availability:** visionOS 26.0+

```swift
struct GeometryProxyCoordinateSpace3D
```

## Topics

### Instance Methods

- [`anchored(in:)`](geometryproxycoordinatespace3d/anchored(in_)~667679.md) — Returns a modified `CoordinateSpace3D` offset to match the provided `anchorPoint` in the original coordinate space.

## Relationships

### Conforms To

- [`CoordinateSpace3D`](../spatial/coordinatespace3d.md) — A type that represents a coordinate space which you can use to convert values to and from other coordinate spaces.

## See Also

### Accessing geometric constructs

- [`Axis`](axis.md) — The horizontal or vertical dimension in a 2D coordinate system.
- [`Angle`](angle.md) — A geometric angle whose value you access in either radians or degrees.
- [`UnitPoint`](unitpoint.md) — A normalized 2D point in a view’s coordinate space.
- [`UnitPoint3D`](unitpoint3d.md) — A normalized 3D point in a view’s coordinate space.
- [`Anchor`](anchor.md) — An opaque value derived from an anchor source and a particular view.
- [`DepthAlignmentID`](depthalignmentid.md) — A type that defines a custom depth alignment guide.
- [`Alignment3D`](alignment3d.md) — An alignment in all three axes.
