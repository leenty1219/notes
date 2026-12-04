---
title: "MKMapFeatureAnnotation"
path: /documentation/mapkit/mkmapfeatureannotation
url: https://developer.apple.com/documentation/mapkit/mkmapfeatureannotation
kind: class
module: MapKit
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, visionOS 1.0+"
---

# MKMapFeatureAnnotation

*Class*

A class that describes an annotation element on the map’s display such as a point of interest, territorial boundary, or physical feature.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, visionOS 1.0+

```swift
class MKMapFeatureAnnotation
```

## Topics

### Customizing the annotation

- [`featureType`](mkmapfeatureannotation/featuretype-swift.property.md) — The type of map feature this annotation represents.
- [`MKMapFeatureAnnotation.FeatureType`](mkmapfeatureannotation/featuretype-swift.enum.md) — Values that describe the kinds of features visible on the map.
- [`iconStyle`](mkmapfeatureannotation/iconstyle.md) — The icon style of a feature annotation.
- [`pointOfInterestCategory`](mkmapfeatureannotation/pointofinterestcategory.md) — The feature annotation’s point of interest category.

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

### Points of interest

- [Identifying unique locations with Place IDs](identifying-unique-locations-with-place-ids.md) — Obtain information about a point of interest that persists over its lifetime.
- [`MKMapFeatureOptions`](mkmapfeatureoptions.md) — A structure you use to tell the map which kinds of features users can interact with.
- [`MKMapItemRequest`](mkmapitemrequest.md) — A utility class you use to request additional information about a map feature.
- [`MKIconStyle`](mkiconstyle.md) — A class you use to customize the annotation view icon of a point of interest (POI) on the map.
- [`MKPointOfInterestFilter`](mkpointofinterestfilter.md) — A filter that includes or excludes point of interest categories from a map view, local search, or local search completer.
- [`MKPointOfInterestCategory`](mkpointofinterestcategory.md) — A point of interest category.
