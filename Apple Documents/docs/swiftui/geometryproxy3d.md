---
title: "GeometryProxy3D"
path: /documentation/swiftui/geometryproxy3d
url: https://developer.apple.com/documentation/swiftui/geometryproxy3d
kind: struct
module: SwiftUI
platforms: "visionOS 1.0+"
---

# GeometryProxy3D

*Structure*

A proxy for access to the size and coordinate space of the container view.

**Availability:** visionOS 1.0+

```swift
struct GeometryProxy3D
```

## Overview

You can use a proxy for anchor resolution.

## Topics

### Accessing geometry characteristics

- [`frame(in:)`](geometryproxy3d/frame(in_)~fa2a69.md) — The container view’s bounds rectangle converted to a defined coordinate space.
- [`size`](geometryproxy3d/size.md) — The size of the container view.
- [`safeAreaInsets`](geometryproxy3d/safeareainsets.md) — The safe area inset of the container view.
- [`subscript(_:)`](geometryproxy3d/subscript(__)~a99b68.md) — Resolves the value of an anchor to the container view.
- [`transform(in:)`](geometryproxy3d/transform(in_)~c2ca00.md) — The container view’s 3D transform converted to a defined coordinate space.

### Instance Methods

- [`coordinateSpace3D(for:)`](geometryproxy3d/coordinatespace3d(for_)~e1a2fa.md) — Returns a value that can be used for `CoordinateSpace3D` based coordinate conversions.

## See Also

### Measuring a view

- [`GeometryReader`](geometryreader.md) — A container view that defines its content as a function of its own size and coordinate space.
- [`GeometryReader3D`](geometryreader3d.md) — A container view that defines its content as a function of its own size and coordinate space.
- [`GeometryProxy`](geometryproxy.md) — A proxy for access to the size and coordinate space (for anchor resolution) of the container view.
- [`reservedRegions(kind:options:layoutDirectionBehavior:)`](geometryproxy/reservedregions(kind_options_layoutdirectionbehavior_)~d9ded2.md) — Returns an array of reserved regions that match the selection options you specify.
- [`ReservedRegion`](reservedregion.md) — A region within a view’s coordinate space that another entity reserves.
- [`coordinateSpace(_:)`](view/coordinatespace(__)~db76e7.md) — Assigns a name to the view’s coordinate space, so other code can operate on dimensions like points and sizes relative to the named space.
- [`CoordinateSpace`](coordinatespace.md) — A resolved coordinate space created by the coordinate space protocol.
- [`CoordinateSpaceProtocol`](coordinatespaceprotocol.md) — A frame of reference within the layout system.
- [`PhysicalMetric`](physicalmetric.md) — Provides access to a value in points that corresponds to the specified physical measurement.
- [`PhysicalMetricsConverter`](physicalmetricsconverter.md) — A physical metrics converter provides conversion between point values and their extent in 3D space, in the form of physical length measurements.
