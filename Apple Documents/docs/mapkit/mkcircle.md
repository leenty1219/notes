---
title: "MKCircle"
path: /documentation/mapkit/mkcircle
url: https://developer.apple.com/documentation/mapkit/mkcircle
kind: class
module: MapKit
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+"
---

# MKCircle

*Class*

A circular overlay with a configurable radius that you center on a geographic coordinate.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+

```swift
class MKCircle
```

## Overview

This class defines the portion of the map that the overlay covers. To draw the region, return an [`MKCircleRenderer`](mkcirclerenderer.md) object from the [`mapView(_:rendererFor:)`](mkmapviewdelegate/mapview(__rendererfor_)~e80e50.md) method of your map view delegate.

## Topics

### Creating a circle overlay

- [`init(center:radius:)`](mkcircle/init(center_radius_)~78798a.md) — Creates and returns a circle object using the specified coordinate and radius.
- [`init(mapRect:)`](mkcircle/init(maprect_)~1e73b4.md) — Creates and returns a circle object that derives the circular area from the specified rectangle.

### Accessing the overlay’s attributes

- [`coordinate`](mkcircle/coordinate.md) — The center point of the circular area, specified as a latitude and longitude.
- [`radius`](mkcircle/radius.md) — The radius of the circular area, in meters.
- [`boundingMapRect`](mkcircle/boundingmaprect.md) — The bounding rectangle of the circular area.

### Initializers

- [`init(centerCoordinate:radius:)`](mkcircle/init(centercoordinate_radius_)~e5b416.md)

## Relationships

### Inherits From

- [`MKShape`](mkshape.md) — An abstract class that defines the basic properties for all shape-based overlay objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`MKAnnotation`](mkannotation.md) — An interface for associating your content with a specific map location.
- [`MKOverlay`](mkoverlay.md) — An interface for associating content with a specific map region.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Circular overlays

- [`MKCircleRenderer`](mkcirclerenderer.md) — The visual representation of a circular overlay.
