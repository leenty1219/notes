---
title: "MKAddress"
path: /documentation/mapkit/mkaddress
url: https://developer.apple.com/documentation/mapkit/mkaddress
kind: class
module: MapKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# MKAddress

*Class*

A class that contains a full address, and, optionally, a short address.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
class MKAddress
```

## Discussion

MapKit capabilities, such as Search and Reverse geocoding, populate the [`MKAddress`](mkaddress.md) of a [`MKMapItem`](mkmapitem.md) with a full address, and a short address, if the framework has one.

When presenting a Place Card using an [`MKMapItemDetailViewController`](mkmapitemdetailviewcontroller.md) or a selection accessory on an annotation you created using an [`MKMapItem`](mkmapitem.md), MapKit uses the full address provided if you create the `MKMapitem` using [`init(location:address:)`](mkmapitem/init(location_address_)~a12996.md).

## Topics

### Creating an address

- [`init(fullAddress:shortAddress:)`](mkaddress/init(fulladdress_shortaddress_)~292873.md) — Initializes a new address with a location’s full address using a string and a short address that provides an abbreviated form of the address such as a street address.

### Getting the full and short addresses

- [`fullAddress`](mkaddress/fulladdress.md) — A string that represents a place’s full address
- [`shortAddress`](mkaddress/shortaddress.md) — A  string that represents the short address of a location, such as it’s street address and city.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Representing places and addresses

- [`MKMapItem`](mkmapitem.md) — A point of interest on the map.
- [`MKAddressRepresentations`](mkaddressrepresentations.md) — A class that provides formatted address strings.
- [`GeoToolbox`](../geotoolbox.md) — Determine place descriptor information for map coordinates.
