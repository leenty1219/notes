---
title: "MKMultiPolygonRenderer"
path: /documentation/mapkit/mkmultipolygonrenderer
url: https://developer.apple.com/documentation/mapkit/mkmultipolygonrenderer
kind: class
module: MapKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+"
---

# MKMultiPolygonRenderer

*Class*

The visual representation of multiple polygon overlays.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+

```swift
class MKMultiPolygonRenderer
```

## Overview

Use this renderer to provide the style for multiple polygons created using [`MKMultiPolygon`](mkmultipolygon.md).

## Topics

### Creating a multipolygon renderer

- [`init(multiPolygon:)`](mkmultipolygonrenderer/init(multipolygon_)~538f81.md) — Creates and returns a renderer that handles drawing for the specified multipolygon overlay object.

### Accessing the multipolygon object

- [`multiPolygon`](mkmultipolygonrenderer/multipolygon.md) — The multipolygon object that the renderer uses to draw the overlay’s contents.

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

### Custom shape overlays

- [`MKPolygon`](mkpolygon.md) — A closed polygon overlay.
- [`MKPolygonRenderer`](mkpolygonrenderer.md) — The visual representation of a single polygon overlay.
- [`MKMultiPolygon`](mkmultipolygon.md) — A collection of multiple closed polygon overlays.
- [`MKOverlayPathRenderer`](mkoverlaypathrenderer.md) — The visual representation of a path-based overlay.
