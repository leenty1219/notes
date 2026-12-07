---
title: "MKOverlayPathRenderer"
path: /documentation/mapkit/mkoverlaypathrenderer
url: https://developer.apple.com/documentation/mapkit/mkoverlaypathrenderer
kind: class
module: MapKit
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+"
---

# MKOverlayPathRenderer

*Class*

The visual representation of a path-based overlay.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+

```swift
class MKOverlayPathRenderer
```

## Overview

Use this renderer when a [`CGPath`](../coregraphics/cgpath.md) object defines your overlay’s shape. By default, this renderer fills the overlay’s shape and represents the strokes of the path using its current attributes.

You can use this class as-is or subclass it to define additional drawing behaviors. If you subclass it, override the [`createPath()`](mkoverlaypathrenderer/createpath().md) method and use that method to build the appropriate path object. To change the path, invalidate it and recreate the path using the new data your subclass obtains.

## Topics

### Creating and managing the path

- [`path`](mkoverlaypathrenderer/path.md) — The path representing the overlay’s shape.
- [`createPath()`](mkoverlaypathrenderer/createpath().md) — Creates the path for the overlay.
- [`invalidatePath()`](mkoverlaypathrenderer/invalidatepath().md) — Updates the path associated with the overlay renderer.

### Accessing the drawing attributes

- [`fillColor`](mkoverlaypathrenderer/fillcolor.md) — The fill color to use for the path.
- [`strokeColor`](mkoverlaypathrenderer/strokecolor.md) — The stroke color to use for the path.
- [`lineWidth`](mkoverlaypathrenderer/linewidth.md) — The stroke width to use for the path.
- [`lineJoin`](mkoverlaypathrenderer/linejoin.md) — The line join style to apply to the corners of the path.
- [`lineCap`](mkoverlaypathrenderer/linecap.md) — The line cap style to apply to the open ends of the path.
- [`miterLimit`](mkoverlaypathrenderer/miterlimit.md) — The limiting value that helps avoid spikes at junctions between connected line segments.
- [`lineDashPhase`](mkoverlaypathrenderer/linedashphase.md) — The offset (in points) at which to start drawing the dash pattern.
- [`lineDashPattern`](mkoverlaypathrenderer/linedashpattern.md) — An array of numbers specifying the dash pattern to use for the path.

### Drawing the path

- [`applyStrokeProperties(to:atZoomScale:)`](mkoverlaypathrenderer/applystrokeproperties(to_atzoomscale_)~d90871.md) — Applies the renderer’s stroke-related drawing properties to the specified graphics context.
- [`applyFillProperties(to:atZoomScale:)`](mkoverlaypathrenderer/applyfillproperties(to_atzoomscale_)~ecf5e5.md) — Applies the receiver’s fill-related drawing properties to the specified graphics context.
- [`strokePath(_:in:)`](mkoverlaypathrenderer/strokepath(__in_)~f15f3a.md) — Draws a line along the specified path.
- [`fillPath(_:in:)`](mkoverlaypathrenderer/fillpath(__in_)~d91adb.md) — Fills the area that the specified path encloses.
- [`shouldRasterize`](mkoverlaypathrenderer/shouldrasterize.md) — A Boolean value that determines whether the overlay path renderer renders the overlay as a bitmap before compositing.

## Relationships

### Inherits From

- [`MKOverlayRenderer`](mkoverlayrenderer.md) — The shared infrastructure for drawing overlays on the map surface.

### Inherited By

- [`MKCircleRenderer`](mkcirclerenderer.md) — The visual representation of a circular overlay.
- [`MKMultiPolygonRenderer`](mkmultipolygonrenderer.md) — The visual representation of multiple polygon overlays.
- [`MKMultiPolylineRenderer`](mkmultipolylinerenderer.md) — A visual representation of multiple polyline overlay objects.
- [`MKPolygonRenderer`](mkpolygonrenderer.md) — The visual representation of a single polygon overlay.
- [`MKPolylineRenderer`](mkpolylinerenderer.md) — A visual representation of any polyline overlay object.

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
- [`MKMultiPolygonRenderer`](mkmultipolygonrenderer.md) — The visual representation of multiple polygon overlays.
