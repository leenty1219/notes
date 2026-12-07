---
title: "MKMultiPolylineRenderer"
path: /documentation/mapkit/mkmultipolylinerenderer
url: https://developer.apple.com/documentation/mapkit/mkmultipolylinerenderer
kind: class
module: MapKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+"
---

# MKMultiPolylineRenderer

*Class*

A visual representation of multiple polyline overlay objects.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+

```swift
class MKMultiPolylineRenderer
```

## Overview

Use the multipolyline renderer to provide the styling of multiple polylines that you create using [`MKMultiPolyline`](mkmultipolyline.md).

## Topics

### Creating a multipolyline renderer

- [`init(multiPolyline:)`](mkmultipolylinerenderer/init(multipolyline_)~7e5580.md) — Creates an object that renders a visual representation of multiple polyline objects.

### Accessing the multipolyline object

- [`multiPolyline`](mkmultipolylinerenderer/multipolyline.md) — An object that represents multiple polyline shapes, each consisting of one or more connected line segments.

## Relationships

### Inherits From

- [`MKOverlayPathRenderer`](mkoverlaypathrenderer.md) — The visual representation of a path-based overlay.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Multiple segment lines

- [`MKPolyline`](mkpolyline.md) — An open polygon overlay consisting of one or more connected line segments.
- [`MKGeodesicPolyline`](mkgeodesicpolyline.md) — An open polygon overlay consisting of line segments that follow the contours of the Earth to create the shortest path between the specified points.
- [`MKMultiPolyline`](mkmultipolyline.md) — A collection of multipolyline shapes, each consisting of one or more connected line segments.
- [`MKPolylineRenderer`](mkpolylinerenderer.md) — A visual representation of any polyline overlay object.
- [`MKGradientPolylineRenderer`](mkgradientpolylinerenderer.md) — A visual representation of any polyline overlay object with a gradient.
