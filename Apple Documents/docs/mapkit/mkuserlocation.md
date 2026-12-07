---
title: "MKUserLocation"
path: /documentation/mapkit/mkuserlocation
url: https://developer.apple.com/documentation/mapkit/mkuserlocation
kind: class
module: MapKit
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+"
---

# MKUserLocation

*Class*

An annotation that reflects the user’s location on the map.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+

```swift
class MKUserLocation
```

## Mentioned in

- [Converting a user’s location to a descriptive placemark](converting-a-user-s-location-to-a-descriptive-placemark.md)

## Overview

You don’t create instances of this class directly. Instead, you retrieve an existing `MKUserLocation` object from the [`userLocation`](mkmapview/userlocation.md) property of the map view that displays in your app.

## Topics

### Determining the user’s location

- [`location`](mkuserlocation/location.md) — The location of the device.
- [`isUpdating`](mkuserlocation/isupdating.md) — A Boolean value that indicates whether the map view is updating the user’s location.
- [`heading`](mkuserlocation/heading.md) — The heading of the user’s location.

### Accessing the user’s location annotation

- [`title`](mkuserlocation/title.md) — The title to display for the user’s location annotation.
- [`subtitle`](mkuserlocation/subtitle.md) — The subtitle to display for the user’s location annotation.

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

### User location

- [Converting a user’s location to a descriptive placemark](converting-a-user-s-location-to-a-descriptive-placemark.md) — Transform the user’s location that displays on a map into an informative textual description by reverse geocoding.
- [`MKUserLocationView`](mkuserlocationview.md) — A configurable annotation that shows the user’s location using the default MapKit style.
