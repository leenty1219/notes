---
title: "MKMapItemAnnotation"
path: /documentation/mapkit/mkmapitemannotation
url: https://developer.apple.com/documentation/mapkit/mkmapitemannotation
kind: class
module: MapKit
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+"
---

# MKMapItemAnnotation

*Class*

An annotation that represents a map item

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+

```swift
class MKMapItemAnnotation
```

## Mentioned in

- [Identifying unique locations with Place IDs](identifying-unique-locations-with-place-ids.md)

## Topics

### Creating a map item annotation

- [`init(mapItem:)`](mkmapitemannotation/init(mapitem_)~51d1d9.md) — Creates a map item annotation

### Accessing the annotation’s map item

- [`mapItem`](mkmapitemannotation/mapitem.md) — The map item represented by this annotation

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`MKAnnotation`](mkannotation.md) — An interface for associating your content with a specific map location.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Location annotations

- [Annotating a Map with Custom Data](annotating-a-map-with-custom-data.md) — Annotate a map with location-specific data using default and customized annotation views and callouts.
- [`MKPointAnnotation`](mkpointannotation.md) — A string-based piece of location-specific data that you apply to a specific point on a map.
- [`MKMarkerAnnotationView`](mkmarkerannotationview.md) — An annotation view that displays a balloon-shaped marker at the designated location.
- [`MKPinAnnotationView`](mkpinannotationview.md) — An annotation view that displays a pin image on the map. *(deprecated)*
