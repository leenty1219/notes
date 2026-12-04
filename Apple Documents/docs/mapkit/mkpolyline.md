---
title: "MKPolyline"
path: /documentation/mapkit/mkpolyline
url: https://developer.apple.com/documentation/mapkit/mkpolyline
kind: class
module: MapKit
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+"
---

# MKPolyline

*Class*

An open polygon overlay consisting of one or more connected line segments.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+

```swift
class MKPolyline
```

## Overview

The points connect end-to-end in the order that you provide them. The first and last points don’t automatically connect to each other.

## Topics

### Creating a polyline overlay

- [`init(points:count:)`](mkpolyline/init(points_count_)~dfdfb9.md) — Creates a polyline object from the specified set of map points.
- [`init(coordinates:count:)`](mkpolyline/init(coordinates_count_)~135d76.md) — Creates a polyline object from the specified set of coordinates.

## Relationships

### Inherits From

- [`MKMultiPoint`](mkmultipoint.md) — An abstract class that defines the common behavior that open and closed polygon overlays share.

### Inherited By

- [`MKGeodesicPolyline`](mkgeodesicpolyline.md) — An open polygon overlay consisting of line segments that follow the contours of the Earth to create the shortest path between the specified points.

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

- [`MKGeodesicPolyline`](mkgeodesicpolyline.md) — An open polygon overlay consisting of line segments that follow the contours of the Earth to create the shortest path between the specified points.
- [`MKMultiPolyline`](mkmultipolyline.md) — A collection of multipolyline shapes, each consisting of one or more connected line segments.
- [`MKPolylineRenderer`](mkpolylinerenderer.md) — A visual representation of any polyline overlay object.
- [`MKMultiPolylineRenderer`](mkmultipolylinerenderer.md) — A visual representation of multiple polyline overlay objects.
- [`MKGradientPolylineRenderer`](mkgradientpolylinerenderer.md) — A visual representation of any polyline overlay object with a gradient.
