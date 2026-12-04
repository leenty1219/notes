---
title: "Angle"
path: /documentation/swiftui/angle
url: https://developer.apple.com/documentation/swiftui/angle
kind: struct
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# Angle

*Structure*

A geometric angle whose value you access in either radians or degrees.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
@frozen struct Angle
```

## Topics

### Getting constant angles

- [`zero`](angle/zero.md)
- [`degrees(_:)`](angle/degrees(__)~cdeed7.md)
- [`radians(_:)`](angle/radians(__)~7802c5.md)

### Creating an angle

- [`init()`](angle/init().md)
- [`init(degrees:)`](angle/init(degrees_)~0927ce.md)
- [`init(radians:)`](angle/init(radians_)~b696d0.md)
- [`init(_:)`](angle/init(__)~00a2b9.md)

### Getting the angle size

- [`degrees`](angle/degrees.md)
- [`radians`](angle/radians.md)

## Relationships

### Conforms To

- [`Animatable`](animatable.md) — A type that describes how to animate a property of a view.
- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Comparable`](../swift/comparable.md) — A type that can be compared using the relational operators `<`, `<=`, `>=`, and `>`.
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Decodable`](../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Accessing geometric constructs

- [`Axis`](axis.md) — The horizontal or vertical dimension in a 2D coordinate system.
- [`UnitPoint`](unitpoint.md) — A normalized 2D point in a view’s coordinate space.
- [`UnitPoint3D`](unitpoint3d.md) — A normalized 3D point in a view’s coordinate space.
- [`Anchor`](anchor.md) — An opaque value derived from an anchor source and a particular view.
- [`DepthAlignmentID`](depthalignmentid.md) — A type that defines a custom depth alignment guide.
- [`Alignment3D`](alignment3d.md) — An alignment in all three axes.
- [`GeometryProxyCoordinateSpace3D`](geometryproxycoordinatespace3d.md) — A representation of a `GeometryProxy3D` which can be used for `CoordinateSpace3D` based conversions.
