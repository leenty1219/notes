---
title: "MKAddressRepresentations"
path: /documentation/mapkit/mkaddressrepresentations
url: https://developer.apple.com/documentation/mapkit/mkaddressrepresentations
kind: class
module: MapKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# MKAddressRepresentations

*Class*

A class that provides formatted address strings.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
class MKAddressRepresentations
```

## Discussion

Use this class to obtain formatted address strings for a place’s full address, city, or region.

## Topics

### Getting parts of an address

- [`cityName`](mkaddressrepresentations/cityname.md) — The name of the city.
- [`cityWithContext`](mkaddressrepresentations/citywithcontext.md) — The city name along with the country name, to provide additional disambiguating context.
- [`regionName`](mkaddressrepresentations/regionname.md) — The region name, such as “United States”.
- [`region`](mkaddressrepresentations/region.md)

### Getting a full address and city name

- [`fullAddress(includingRegion:singleLine:)`](mkaddressrepresentations/fulladdress(includingregion_singleline_)~cf232c.md) — Returns the the location’s full address, optionally including the country or on a single link without line breaks.
- [`cityWithContext(_:)`](mkaddressrepresentations/citywithcontext(__)~5a676c.md) — The city name and, optionally and if applicable, state and region to provide additional disambiguating context.

### Controlling the degree of disambiguation to include in an address representation

- [`MKAddressRepresentations.ContextStyle`](mkaddressrepresentations/contextstyle.md) — Values that describe the degree of disambiguation context to include in an address representation.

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
- [`MKAddress`](mkaddress.md) — A class that contains a full address, and, optionally, a short address.
- [`GeoToolbox`](../geotoolbox.md) — Determine place descriptor information for map coordinates.
