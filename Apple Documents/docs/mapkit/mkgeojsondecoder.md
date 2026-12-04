---
title: "MKGeoJSONDecoder"
path: /documentation/mapkit/mkgeojsondecoder
url: https://developer.apple.com/documentation/mapkit/mkgeojsondecoder
kind: class
module: MapKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# MKGeoJSONDecoder

*Class*

An object that decodes GeoJSON objects into MapKit types.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
class MKGeoJSONDecoder
```

## Overview

The GeoJSON decoder returns objects that conform to the [`MKGeoJSONObject`](mkgeojsonobject.md) protocol.

## Topics

### Decoding GeoJSON objects

- [`decode(_:)`](mkgeojsondecoder/decode(__)~8025df.md) — Decodes the provided data into native MapKit types that a map can display.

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

### Geographical features

- [Displaying an Indoor Map](displaying-an-indoor-map.md) — Use the Indoor Mapping Data Format (IMDF) to show an indoor map with custom overlays and points of interest.
- [`MKGeoJSONFeature`](mkgeojsonfeature.md) — The decoded representation of a GeoJSON feature.
- [`MKGeoJSONObject`](mkgeojsonobject.md) — Objects that the GeoJSON decoder can return.
