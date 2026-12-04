---
title: "MKMapItemRequest"
path: /documentation/mapkit/mkmapitemrequest
url: https://developer.apple.com/documentation/mapkit/mkmapitemrequest
kind: class
module: MapKit
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 15.0+, tvOS 18.0+, visionOS 1.0+, watchOS 11.0+"
---

# MKMapItemRequest

*Class*

A utility class you use to request additional information about a map feature.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 15.0+, tvOS 18.0+, visionOS 1.0+, watchOS 11.0+

```swift
class MKMapItemRequest
```

## Mentioned in

- [Identifying unique locations with Place IDs](identifying-unique-locations-with-place-ids.md)

## Topics

### Creating a request

- [`init(feature:)`](mkmapitemrequest/init(feature_)~117117.md) — Creates a new map item request with the specified map feature.
- [`init(mapItemIdentifier:)`](mkmapitemrequest/init(mapitemidentifier_)~89d891.md) — Create a request with a map item identifier.
- [`init(mapFeatureAnnotation:)`](mkmapitemrequest/init(mapfeatureannotation_)~0c8c4a.md) — Creates a new map item request with the specified feature annotation.

### Configuring the item request

- [`mapFeature`](mkmapitemrequest/mapfeature.md) — The map feature.
- [`mapFeatureAnnotation`](mkmapitemrequest/mapfeatureannotation.md) — The feature annotation.
- [`mapItemIdentifier`](mkmapitemrequest/mapitemidentifier.md) — The map item identifer.
- [`feature`](mkmapitemrequest/feature.md) — The map feature. *(deprecated)*
- [`featureAnnotation`](mkmapitemrequest/featureannotation.md) — The feature annotation. *(deprecated)*
- [`placeDescriptor`](mkmapitemrequest/placedescriptor.md) — The place descriptor that contains information that’s helpful in uniquely identifying this place.

### Starting and stopping requests

- [`cancel()`](mkmapitemrequest/cancel().md) — Cancels an in-progress map item request.
- [`getMapItem(completionHandler:)`](mkmapitemrequest/getmapitem(completionhandler_)~0991fe.md) — Requests a map item and calls the provided completion handler.

### Checking the status of a request

- [`isCancelled`](mkmapitemrequest/iscancelled.md) — A Boolean value that indicates if the cancellation of the request was successful.
- [`isLoading`](mkmapitemrequest/isloading.md) — A Boolean value that indicates if the request is loading.

### Initializers

- [`init(placeDescriptor:)`](mkmapitemrequest/init(placedescriptor_)~4bebe0.md) — Creates a new map item request with the specified place descriptor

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

### Points of interest

- [Identifying unique locations with Place IDs](identifying-unique-locations-with-place-ids.md) — Obtain information about a point of interest that persists over its lifetime.
- [`MKMapFeatureAnnotation`](mkmapfeatureannotation.md) — A class that describes an annotation element on the map’s display such as a point of interest, territorial boundary, or physical feature.
- [`MKMapFeatureOptions`](mkmapfeatureoptions.md) — A structure you use to tell the map which kinds of features users can interact with.
- [`MKIconStyle`](mkiconstyle.md) — A class you use to customize the annotation view icon of a point of interest (POI) on the map.
- [`MKPointOfInterestFilter`](mkpointofinterestfilter.md) — A filter that includes or excludes point of interest categories from a map view, local search, or local search completer.
- [`MKPointOfInterestCategory`](mkpointofinterestcategory.md) — A point of interest category.
