---
title: "MKMultiPolyline"
path: /documentation/mapkit/mkmultipolyline
url: https://developer.apple.com/documentation/mapkit/mkmultipolyline
kind: class
module: MapKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# MKMultiPolyline

*Class*

A collection of multipolyline shapes, each consisting of one or more connected line segments.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
class MKMultiPolyline
```

## Overview

Use a [`MKMultiPolyline`](mkmultipolyline.md) object when you have multiple distinct polyline shapes that you intend to render using the same style.

## Topics

### Creating a multipolyline object

- [`init(_:)`](mkmultipolyline/init(__)~00a2b9.md) — Creates a multipolyline object using the provided polylines.

### Accessing polyline objects

- [`polylines`](mkmultipolyline/polylines.md) — An array containing the polyline objects that make up the multipolyline object.

### Initializers

- [`init(polylines:)`](mkmultipolyline/init(polylines_)~15bf9d.md)

## Relationships

### Inherits From

- [`MKShape`](mkshape.md) — An abstract class that defines the basic properties for all shape-based overlay objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`MKAnnotation`](mkannotation.md) — An interface for associating your content with a specific map location.
- [`MKGeoJSONObject`](mkgeojsonobject.md) — Objects that the GeoJSON decoder can return.
- [`MKOverlay`](mkoverlay.md) — An interface for associating content with a specific map region.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Multiple segment lines

- [`MKPolyline`](mkpolyline.md) — An open polygon overlay consisting of one or more connected line segments.
- [`MKGeodesicPolyline`](mkgeodesicpolyline.md) — An open polygon overlay consisting of line segments that follow the contours of the Earth to create the shortest path between the specified points.
- [`MKPolylineRenderer`](mkpolylinerenderer.md) — A visual representation of any polyline overlay object.
- [`MKMultiPolylineRenderer`](mkmultipolylinerenderer.md) — A visual representation of multiple polyline overlay objects.
- [`MKGradientPolylineRenderer`](mkgradientpolylinerenderer.md) — A visual representation of any polyline overlay object with a gradient.
