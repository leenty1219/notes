---
title: "Axis"
path: /documentation/swiftui/axis
url: https://developer.apple.com/documentation/swiftui/axis
kind: enum
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# Axis

*Enumeration*

The horizontal or vertical dimension in a 2D coordinate system.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
@frozen enum Axis
```

## Topics

### Getting axes

- [`Axis.horizontal`](axis/horizontal.md) — The horizontal dimension.
- [`Axis.vertical`](axis/vertical.md) — The vertical dimension.

### Getting all axes

- [`Axis.Set`](axis/set.md) — An efficient set of axes.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`CaseIterable`](../swift/caseiterable.md) — A type that provides a collection of all of its values.
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Accessing geometric constructs

- [`Angle`](angle.md) — A geometric angle whose value you access in either radians or degrees.
- [`UnitPoint`](unitpoint.md) — A normalized 2D point in a view’s coordinate space.
- [`UnitPoint3D`](unitpoint3d.md) — A normalized 3D point in a view’s coordinate space.
- [`Anchor`](anchor.md) — An opaque value derived from an anchor source and a particular view.
- [`DepthAlignmentID`](depthalignmentid.md) — A type that defines a custom depth alignment guide.
- [`Alignment3D`](alignment3d.md) — An alignment in all three axes.
- [`GeometryProxyCoordinateSpace3D`](geometryproxycoordinatespace3d.md) — A representation of a `GeometryProxy3D` which can be used for `CoordinateSpace3D` based conversions.
