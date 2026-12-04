---
title: "MKCircleRenderer"
path: /documentation/mapkit/mkcirclerenderer
url: https://developer.apple.com/documentation/mapkit/mkcirclerenderer
kind: class
module: MapKit
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+"
---

# MKCircleRenderer

*Class*

The visual representation of a circular overlay.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+

```swift
class MKCircleRenderer
```

## Overview

This renderer fills and strokes the circular region that the overlay object represents. You can change the color and other drawing attributes of the circle by modifying the properties it inherits from the main class. You typically use this class as-is and don’t subclass it.

You create an instance of this class in your map view delegate’s [`mapView(_:rendererFor:)`](mkmapviewdelegate/mapview(__rendererfor_)~e80e50.md) method.

## Topics

### Creating a circle renderer

- [`init(circle:)`](mkcirclerenderer/init(circle_)~b64a38.md) — Creates a new overlay view using the specified circle overlay object.

### Accessing the overlay object

- [`circle`](mkcirclerenderer/circle.md) — The circle overlay object that contains the information for drawing the overlay.

### Accessing the stroke

- [`strokeStart`](mkcirclerenderer/strokestart.md) — The unit distance along the circle where the stroke starts.
- [`strokeEnd`](mkcirclerenderer/strokeend.md) — The unit distance along the circle where the stroke ends.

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

### Circular overlays

- [`MKCircle`](mkcircle.md) — A circular overlay with a configurable radius that you center on a geographic coordinate.
