---
title: "MKMultiPolygon"
path: /documentation/mapkit/mkmultipolygon
url: https://developer.apple.com/documentation/mapkit/mkmultipolygon
kind: class
module: MapKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# MKMultiPolygon

*Class*

A collection of multiple closed polygon overlays.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
class MKMultiPolygon
```

## Overview

Use a [`MKMultiPolygon`](mkmultipolygon.md) when you have multiple distinct polygon shapes that you intend to render using the same style.

## Topics

### Creating a multipolygon

- [`init(_:)`](mkmultipolygon/init(__)~00a2b9.md) — Creates a multipolygon object using the provided polygons.

### Accessing polygons

- [`polygons`](mkmultipolygon/polygons.md) — An array containing the polygons that make up the multipolygon object.

### Initializers

- [`init(polygons:)`](mkmultipolygon/init(polygons_)~c4e0c4.md)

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

### Custom shape overlays

- [`MKPolygon`](mkpolygon.md) — A closed polygon overlay.
- [`MKPolygonRenderer`](mkpolygonrenderer.md) — The visual representation of a single polygon overlay.
- [`MKMultiPolygonRenderer`](mkmultipolygonrenderer.md) — The visual representation of multiple polygon overlays.
- [`MKOverlayPathRenderer`](mkoverlaypathrenderer.md) — The visual representation of a path-based overlay.
