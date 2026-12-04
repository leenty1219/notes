---
title: "MKShape"
path: /documentation/mapkit/mkshape
url: https://developer.apple.com/documentation/mapkit/mkshape
kind: class
module: MapKit
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+"
---

# MKShape

*Class*

An abstract class that defines the basic properties for all shape-based overlay objects.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+

```swift
class MKShape
```

## Overview

You can’t instantiate this class directly; use a subclass instead. Subclasses are responsible for defining the geometry of the shape and providing an appropriate value for the coordinate property they inherit from the [`MKAnnotation`](mkannotation.md) protocol.

## Topics

### Accessing the shape attributes

- [`title`](mkshape/title.md) — The title of the shape annotation.
- [`subtitle`](mkshape/subtitle.md) — The subtitle of the shape annotation.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Inherited By

- [`MKCircle`](mkcircle.md) — A circular overlay with a configurable radius that you center on a geographic coordinate.
- [`MKMultiPoint`](mkmultipoint.md) — An abstract class that defines the common behavior that open and closed polygon overlays share.
- [`MKMultiPolygon`](mkmultipolygon.md) — A collection of multiple closed polygon overlays.
- [`MKMultiPolyline`](mkmultipolyline.md) — A collection of multipolyline shapes, each consisting of one or more connected line segments.
- [`MKPointAnnotation`](mkpointannotation.md) — A string-based piece of location-specific data that you apply to a specific point on a map.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`MKAnnotation`](mkannotation.md) — An interface for associating your content with a specific map location.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Shared behavior

- [`MKOverlay`](mkoverlay.md) — An interface for associating content with a specific map region.
- [`MKOverlayRenderer`](mkoverlayrenderer.md) — The shared infrastructure for drawing overlays on the map surface.
- [`MKMultiPoint`](mkmultipoint.md) — An abstract class that defines the common behavior that open and closed polygon overlays share.
- [`MKPlacemark`](mkplacemark.md) — A user-friendly description of a location on the map. *(deprecated)*
