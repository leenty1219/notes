---
title: "MKGeoJSONFeature"
path: /documentation/mapkit/mkgeojsonfeature
url: https://developer.apple.com/documentation/mapkit/mkgeojsonfeature
kind: class
module: MapKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# MKGeoJSONFeature

*Class*

The decoded representation of a GeoJSON feature.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
class MKGeoJSONFeature
```

## Overview

A feature is an object with associated geometry and optional properties in JSON that you define. MapKit exposes these optional properties, but treats them as opaque. [`MKGeoJSONFeature`](mkgeojsonfeature.md) is one of the classes that the GeoJSON decoder ([`MKGeoJSONDecoder`](mkgeojsondecoder.md)) can return.

See the GeoJSON standards specification [RFC 7946](https://tools.ietf.org/html/rfc7946#section-3.2) for more information about `Feature` objects.

## Topics

### Feature properties

- [`geometry`](mkgeojsonfeature/geometry.md) — The shape or shapes associated with the GeoJSON feature.
- [`identifier`](mkgeojsonfeature/identifier.md) — An optional identifier the class returns as a string.
- [`properties`](mkgeojsonfeature/properties.md) — Optional serialized JSON data that corresponds to the properties key.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`MKGeoJSONObject`](mkgeojsonobject.md) — Objects that the GeoJSON decoder can return.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Geographical features

- [Displaying an Indoor Map](displaying-an-indoor-map.md) — Use the Indoor Mapping Data Format (IMDF) to show an indoor map with custom overlays and points of interest.
- [`MKGeoJSONDecoder`](mkgeojsondecoder.md) — An object that decodes GeoJSON objects into MapKit types.
- [`MKGeoJSONObject`](mkgeojsonobject.md) — Objects that the GeoJSON decoder can return.
