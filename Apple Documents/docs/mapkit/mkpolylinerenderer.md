---
title: "MKPolylineRenderer"
path: /documentation/mapkit/mkpolylinerenderer
url: https://developer.apple.com/documentation/mapkit/mkpolylinerenderer
kind: class
module: MapKit
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+"
---

# MKPolylineRenderer

*Class*

A visual representation of any polyline overlay object.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+

```swift
class MKPolylineRenderer
```

## Overview

This renderer strokes the line only; it doesn’t fill it. You can change the color and other drawing attributes of the polyline by modifying the properties it inherits from the main class. You typically use this class as-is and don’t subclass it.

## Topics

### Creating a polyline renderer

- [`init(polyline:)`](mkpolylinerenderer/init(polyline_)~1dde8d.md) — Creates a new overlay view using the specified polyline overlay object.

### Accessing the polyline overlay

- [`polyline`](mkpolylinerenderer/polyline.md) — The polyline overlay object that contains the information for drawing the overlay.

### Accessing the stroke

- [`strokeStart`](mkpolylinerenderer/strokestart.md) — The unit distance along the line where the stroke starts.
- [`strokeEnd`](mkpolylinerenderer/strokeend.md) — The unit distance along the line where the stroke ends.

## Relationships

### Inherits From

- [`MKOverlayPathRenderer`](mkoverlaypathrenderer.md) — The visual representation of a path-based overlay.

### Inherited By

- [`MKGradientPolylineRenderer`](mkgradientpolylinerenderer.md) — A visual representation of any polyline overlay object with a gradient.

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
- [`MKMultiPolylineRenderer`](mkmultipolylinerenderer.md) — A visual representation of multiple polyline overlay objects.
- [`MKGradientPolylineRenderer`](mkgradientpolylinerenderer.md) — A visual representation of any polyline overlay object with a gradient.
