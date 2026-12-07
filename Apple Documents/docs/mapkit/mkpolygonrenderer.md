---
title: "MKPolygonRenderer"
path: /documentation/mapkit/mkpolygonrenderer
url: https://developer.apple.com/documentation/mapkit/mkpolygonrenderer
kind: class
module: MapKit
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+"
---

# MKPolygonRenderer

*Class*

The visual representation of a single polygon overlay.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+

```swift
class MKPolygonRenderer
```

## Overview

This renderer creates the polygon overlay by first filling the shape and then representing its outline with strokes. You can change the color and other drawing attributes of the polygon by modifying the properties inherited from the parent class.

## Topics

### Creating a polygon renderer

- [`init(polygon:)`](mkpolygonrenderer/init(polygon_)~731144.md) — Creates a new renderer that handles drawing for the specified polygon overlay object.

### Accessing the polygon overlay object

- [`polygon`](mkpolygonrenderer/polygon.md) — The polygon object that contains the information used to draw the overlay’s contents.

### Accessing the stroke

- [`strokeStart`](mkpolygonrenderer/strokestart.md) — The unit distance along the polygon where the stroke starts.
- [`strokeEnd`](mkpolygonrenderer/strokeend.md) — The unit distance along the polygon where the stroke ends.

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
- [`MKMultiPolygon`](mkmultipolygon.md) — A collection of multiple closed polygon overlays.
- [`MKMultiPolygonRenderer`](mkmultipolygonrenderer.md) — The visual representation of multiple polygon overlays.
- [`MKOverlayPathRenderer`](mkoverlaypathrenderer.md) — The visual representation of a path-based overlay.
