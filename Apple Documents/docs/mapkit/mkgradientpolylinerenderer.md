---
title: "MKGradientPolylineRenderer"
path: /documentation/mapkit/mkgradientpolylinerenderer
url: https://developer.apple.com/documentation/mapkit/mkgradientpolylinerenderer
kind: class
module: MapKit
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+"
---

# MKGradientPolylineRenderer

*Class*

A visual representation of any polyline overlay object with a gradient.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+

```swift
class MKGradientPolylineRenderer
```

## Overview

This renderer only applies a stroke to the line; it doesn’t fill it. Set the gradients with [`setColors:atLocations:`](mkgradientpolylinerenderer/setcolors_atlocations_~c71aa4.md) and pair colors to locations that MapKit represents as unit distance values along the distance of the polyline. Don’t subclass `MKGradientPolylineRenderer`. Use the class as-is.

The gradient displays itself along the direction of the line.

## Topics

### Accessing the gradient colors

- [`setColors(_:locations:)`](mkgradientpolylinerenderer/setcolors(__locations_)-3xrou~f3cfea.md) — Sets the iOS colors and corresponding unit distance values to create gradients.
- [`setColors(_:locations:)`](mkgradientpolylinerenderer/setcolors(__locations_)-1tuft~72e310.md) — Sets the macOS colors and corresponding unit distance values to create gradients.
- [`colors`](mkgradientpolylinerenderer/colors.md) — An array that represents the gradient’s color transition points.
- [`locations`](mkgradientpolylinerenderer/locations-7k6qz.md) — An array of location indexes that correspond to their respective colors.

## Relationships

### Inherits From

- [`MKPolylineRenderer`](mkpolylinerenderer.md) — A visual representation of any polyline overlay object.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Multiple segment lines

- [`MKPolyline`](mkpolyline.md) — An open polygon overlay consisting of one or more connected line segments.
- [`MKGeodesicPolyline`](mkgeodesicpolyline.md) — An open polygon overlay consisting of line segments that follow the contours of the Earth to create the shortest path between the specified points.
- [`MKMultiPolyline`](mkmultipolyline.md) — A collection of multipolyline shapes, each consisting of one or more connected line segments.
- [`MKPolylineRenderer`](mkpolylinerenderer.md) — A visual representation of any polyline overlay object.
- [`MKMultiPolylineRenderer`](mkmultipolylinerenderer.md) — A visual representation of multiple polyline overlay objects.
