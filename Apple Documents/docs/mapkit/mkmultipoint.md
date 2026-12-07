---
title: "MKMultiPoint"
path: /documentation/mapkit/mkmultipoint
url: https://developer.apple.com/documentation/mapkit/mkmultipoint
kind: class
module: MapKit
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+"
---

# MKMultiPoint

*Class*

An abstract class that defines the common behavior that open and closed polygon overlays share.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+

```swift
class MKMultiPoint
```

## Overview

Don’t create instances of this class directly. Instead, create instances of the [`MKPolygon`](mkpolygon.md) or [`MKPolyline`](mkpolyline.md) classes. However, you can use the methods and property of this class to access information about the specific points associated with the line or polygon.

## Topics

### Accessing the points in the shape

- [`points()`](mkmultipoint/points().md) — Returns an array of map points associated with the shape.
- [`pointCount`](mkmultipoint/pointcount.md) — The number of points associated with the shape.
- [`location(atPointIndex:)`](mkmultipoint/location(atpointindex_)~b6e486.md) — Translates a point index into a unit distance along the shape.
- [`locations(at:)`](mkmultipoint/locations(at_)~f661cf.md) — Translates a point index set into a unit distance along the shape.

### Getting coordinate values

- [`getCoordinates(_:range:)`](mkmultipoint/getcoordinates(__range_)~d38c44.md) — Retrieves one or more points associated with the shape and converts them to coordinate values.

## Relationships

### Inherits From

- [`MKShape`](mkshape.md) — An abstract class that defines the basic properties for all shape-based overlay objects.

### Inherited By

- [`MKPolygon`](mkpolygon.md) — A closed polygon overlay.
- [`MKPolyline`](mkpolyline.md) — An open polygon overlay consisting of one or more connected line segments.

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
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Shared behavior

- [`MKOverlay`](mkoverlay.md) — An interface for associating content with a specific map region.
- [`MKOverlayRenderer`](mkoverlayrenderer.md) — The shared infrastructure for drawing overlays on the map surface.
- [`MKShape`](mkshape.md) — An abstract class that defines the basic properties for all shape-based overlay objects.
- [`MKPlacemark`](mkplacemark.md) — A user-friendly description of a location on the map. *(deprecated)*
