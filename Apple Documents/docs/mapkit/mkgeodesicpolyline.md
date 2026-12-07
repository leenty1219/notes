---
title: "MKGeodesicPolyline"
path: /documentation/mapkit/mkgeodesicpolyline
url: https://developer.apple.com/documentation/mapkit/mkgeodesicpolyline
kind: class
module: MapKit
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+"
---

# MKGeodesicPolyline

*Class*

An open polygon overlay consisting of line segments that follow the contours of the Earth to create the shortest path between the specified points.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+

```swift
class MKGeodesicPolyline
```

## Overview

A geodesic polyline contains a set of points that connect end-to-end in the order that you provide them. The first and last points don’t automatically connect to each other. When displaying on a two-dimensional map view, the line segment between any two points may appear curved.

## Topics

### Creating a geodesic polyline overlay

- [`init(points:count:)`](mkgeodesicpolyline/init(points_count_)~dfdfb9.md) — Creates and returns a geodesic polyline using the specified map points.
- [`init(coordinates:count:)`](mkgeodesicpolyline/init(coordinates_count_)~135d76.md) — Creates and returns a geodesic polyline using the specified coordinates.

## Relationships

### Inherits From

- [`MKPolyline`](mkpolyline.md) — An open polygon overlay consisting of one or more connected line segments.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`MKAnnotation`](mkannotation.md) — An interface for associating your content with a specific map location.
- [`MKGeoJSONObject`](mkgeojsonobject.md) — Objects that the GeoJSON decoder can return.
- [`MKOverlay`](mkoverlay.md) — An interface for associating content with a specific map region.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Multiple segment lines

- [`MKPolyline`](mkpolyline.md) — An open polygon overlay consisting of one or more connected line segments.
- [`MKMultiPolyline`](mkmultipolyline.md) — A collection of multipolyline shapes, each consisting of one or more connected line segments.
- [`MKPolylineRenderer`](mkpolylinerenderer.md) — A visual representation of any polyline overlay object.
- [`MKMultiPolylineRenderer`](mkmultipolylinerenderer.md) — A visual representation of multiple polyline overlay objects.
- [`MKGradientPolylineRenderer`](mkgradientpolylinerenderer.md) — A visual representation of any polyline overlay object with a gradient.
