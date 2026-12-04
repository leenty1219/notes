---
title: "Anchor"
path: /documentation/swiftui/anchor
url: https://developer.apple.com/documentation/swiftui/anchor
kind: struct
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# Anchor

*Structure*

An opaque value derived from an anchor source and a particular view.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
@frozen struct Anchor<Value>
```

## Overview

You can convert the anchor to a `Value` in the coordinate space of a target view by using a [`GeometryProxy`](geometryproxy.md) to specify the target view.

## Topics

### Getting the anchor’s source

- [`Anchor.Source`](anchor/source.md) — A type-erased geometry value that produces an anchored value of a given type.

## Relationships

### Conforms To

- [`CoordinateSpaceValue3D`](../spatial/coordinatespacevalue3d.md) — An opaque value which can be resolved to a concrete value in a `CoordinateSpace3D`
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Accessing geometric constructs

- [`Axis`](axis.md) — The horizontal or vertical dimension in a 2D coordinate system.
- [`Angle`](angle.md) — A geometric angle whose value you access in either radians or degrees.
- [`UnitPoint`](unitpoint.md) — A normalized 2D point in a view’s coordinate space.
- [`UnitPoint3D`](unitpoint3d.md) — A normalized 3D point in a view’s coordinate space.
- [`DepthAlignmentID`](depthalignmentid.md) — A type that defines a custom depth alignment guide.
- [`Alignment3D`](alignment3d.md) — An alignment in all three axes.
- [`GeometryProxyCoordinateSpace3D`](geometryproxycoordinatespace3d.md) — A representation of a `GeometryProxy3D` which can be used for `CoordinateSpace3D` based conversions.
