---
title: "CoordinateSpace"
path: /documentation/swiftui/coordinatespace
url: https://developer.apple.com/documentation/swiftui/coordinatespace
kind: enum
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# CoordinateSpace

*Enumeration*

A resolved coordinate space created by the coordinate space protocol.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
enum CoordinateSpace
```

## Overview

You don’t typically use `CoordinateSpace` directly. Instead, use the static properties and functions of `CoordinateSpaceProtocol` such as `.global`, `.local`, and `.named(_:)`.

## Topics

### Getting coordinate spaces

- [`CoordinateSpace.global`](coordinatespace/global.md) — The global coordinate space at the root of the view hierarchy.
- [`CoordinateSpace.local`](coordinatespace/local.md) — The local coordinate space of the current view.
- [`CoordinateSpace.named(_:)`](coordinatespace/named(__)~e339c4.md) — A named reference to a view’s local coordinate space.

### Testing a space

- [`isGlobal`](coordinatespace/isglobal.md)
- [`isLocal`](coordinatespace/islocal.md)

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.

## See Also

### Measuring a view

- [`GeometryReader`](geometryreader.md) — A container view that defines its content as a function of its own size and coordinate space.
- [`GeometryReader3D`](geometryreader3d.md) — A container view that defines its content as a function of its own size and coordinate space.
- [`GeometryProxy`](geometryproxy.md) — A proxy for access to the size and coordinate space (for anchor resolution) of the container view.
- [`reservedRegions(kind:options:layoutDirectionBehavior:)`](geometryproxy/reservedregions(kind_options_layoutdirectionbehavior_)~d9ded2.md) — Returns an array of reserved regions that match the selection options you specify.
- [`ReservedRegion`](reservedregion.md) — A region within a view’s coordinate space that another entity reserves.
- [`GeometryProxy3D`](geometryproxy3d.md) — A proxy for access to the size and coordinate space of the container view.
- [`coordinateSpace(_:)`](view/coordinatespace(__)~db76e7.md) — Assigns a name to the view’s coordinate space, so other code can operate on dimensions like points and sizes relative to the named space.
- [`CoordinateSpaceProtocol`](coordinatespaceprotocol.md) — A frame of reference within the layout system.
- [`PhysicalMetric`](physicalmetric.md) — Provides access to a value in points that corresponds to the specified physical measurement.
- [`PhysicalMetricsConverter`](physicalmetricsconverter.md) — A physical metrics converter provides conversion between point values and their extent in 3D space, in the form of physical length measurements.
