---
title: "MKPointAnnotation"
path: /documentation/mapkit/mkpointannotation
url: https://developer.apple.com/documentation/mapkit/mkpointannotation
kind: class
module: MapKit
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+"
---

# MKPointAnnotation

*Class*

A string-based piece of location-specific data that you apply to a specific point on a map.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+

```swift
class MKPointAnnotation
```

## Overview

You use this class, rather than define a custom annotation object, in situations where all you want to do is display a title string at the specified point on the map.

## Topics

### Creating a Point Annotation

- [`init()`](mkpointannotation/init().md) — Creates a map annotation that shows a title string at a point on a map.
- [`init(coordinate:)`](mkpointannotation/init(coordinate_)~370c1a.md) — Creates a point annotation at the specified coordinate on the map.
- [`init(coordinate:title:subtitle:)`](mkpointannotation/init(coordinate_title_subtitle_)~c7f82b.md) — Creates a point annotation displaying a title and subtitle string at the specified coordinate on the map.

### Accessing the Annotation’s Location

- [`coordinate`](mkpointannotation/coordinate.md) — The coordinate point of the annotation.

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
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Location annotations

- [Annotating a Map with Custom Data](annotating-a-map-with-custom-data.md) — Annotate a map with location-specific data using default and customized annotation views and callouts.
- [`MKMapItemAnnotation`](mkmapitemannotation.md) — An annotation that represents a map item
- [`MKMarkerAnnotationView`](mkmarkerannotationview.md) — An annotation view that displays a balloon-shaped marker at the designated location.
- [`MKPinAnnotationView`](mkpinannotationview.md) — An annotation view that displays a pin image on the map. *(deprecated)*
