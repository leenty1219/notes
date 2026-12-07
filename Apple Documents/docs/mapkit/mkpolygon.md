---
title: "MKPolygon"
path: /documentation/mapkit/mkpolygon
url: https://developer.apple.com/documentation/mapkit/mkpolygon
kind: class
module: MapKit
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+"
---

# MKPolygon

*Class*

A closed polygon overlay.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+

```swift
class MKPolygon
```

## Overview

The points you add to this overlay connect end-to-end in the order you provide them. The first and last points connect to each other to create a closed shape.

When creating a polygon, you can mask out portions of the polygon by specifying one or more interior polygons. For the polygons you specify, this class uses the even-odd fill rule to determine the final occupied area. When applied to overlapping polygons, this rule can cause the framework to mask specific regions out and thereby remove them from the total occupied area. For more information about how fill rules apply to paths, see [Paths](https://developer.apple.com/library/archive/documentation/GraphicsImaging/Conceptual/drawingwithquartz2d/dq_paths/dq_paths.html#//apple_ref/doc/uid/TP30001066-CH211) in [Quartz 2D Programming Guide](https://developer.apple.com/library/archive/documentation/GraphicsImaging/Conceptual/drawingwithquartz2d/Introduction/Introduction.html#//apple_ref/doc/uid/TP30001066).

## Topics

### Creating a polygon overlay

- [`init(points:count:)`](mkpolygon/init(points_count_)~dfdfb9.md) — Creates and returns a polygon object from the specified set of map points.
- [`init(points:count:interiorPolygons:)`](mkpolygon/init(points_count_interiorpolygons_)~54ad62.md) — Creates and returns a polygon object from the specified set of map points and interior polygons.
- [`init(coordinates:count:)`](mkpolygon/init(coordinates_count_)~135d76.md) — Creates and returns a polygon object from the specified set of coordinates.
- [`init(coordinates:count:interiorPolygons:)`](mkpolygon/init(coordinates_count_interiorpolygons_)~f4ebcd.md) — Creates and returns a polygon object from the specified set of coordinates and interior polygons.

### Accessing the interior polygons

- [`interiorPolygons`](mkpolygon/interiorpolygons.md) — The array of polygons that nest inside the enclosing polygon.

## Relationships

### Inherits From

- [`MKMultiPoint`](mkmultipoint.md) — An abstract class that defines the common behavior that open and closed polygon overlays share.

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

### Custom shape overlays

- [`MKPolygonRenderer`](mkpolygonrenderer.md) — The visual representation of a single polygon overlay.
- [`MKMultiPolygon`](mkmultipolygon.md) — A collection of multiple closed polygon overlays.
- [`MKMultiPolygonRenderer`](mkmultipolygonrenderer.md) — The visual representation of multiple polygon overlays.
- [`MKOverlayPathRenderer`](mkoverlaypathrenderer.md) — The visual representation of a path-based overlay.
