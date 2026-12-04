---
title: "MKPointOfInterestFilter"
path: /documentation/mapkit/mkpointofinterestfilter
url: https://developer.apple.com/documentation/mapkit/mkpointofinterestfilter
kind: class
module: MapKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# MKPointOfInterestFilter

*Class*

A filter that includes or excludes point of interest categories from a map view, local search, or local search completer.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
class MKPointOfInterestFilter
```

## Overview

You can apply a point of interest filter in a map view ([`pointOfInterestFilter`](mkmapview/pointofinterestfilter.md)), a local search request ([`pointOfInterestFilter`](mklocalsearchcompleter/pointofinterestfilter.md)), a search completer ([`pointOfInterestFilter`](mklocalsearchcompleter/pointofinterestfilter.md)), and in snapshot options ([`pointOfInterestFilter`](mkmapsnapshotter/options/pointofinterestfilter.md)).

## Topics

### Creating filters

- [`excludingAll`](mkpointofinterestfilter/excludingall.md) — A filter that excludes all point of interest categories.
- [`includingAll`](mkpointofinterestfilter/includingall.md) — A filter that includes all point of interest categories.
- [`init(excluding:)`](mkpointofinterestfilter/init(excluding_)~c4b0ea.md) — Initialize the point of interest filter with a list of categories to exclude.
- [`init(including:)`](mkpointofinterestfilter/init(including_)~36123f.md) — Initialize the point of interest filter with a list of categories to include.

### Querying filter behavior

- [`excludes(_:)`](mkpointofinterestfilter/excludes(__)~b0de2c.md) — Returns a Boolean value indicating whether the filter excludes the point of interest category.
- [`includes(_:)`](mkpointofinterestfilter/includes(__)~45cf49.md) — Returns a Boolean value indicating whether the filter includes the point of interest category.

### Initializers

- [`init(coder:)`](mkpointofinterestfilter/init(coder_)~4dd5ba.md)
- [`init(excludingCategories:)`](mkpointofinterestfilter/init(excludingcategories_)~190125.md)
- [`init(includingCategories:)`](mkpointofinterestfilter/init(includingcategories_)~6d19f8.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.

## See Also

### Points of interest

- [Identifying unique locations with Place IDs](identifying-unique-locations-with-place-ids.md) — Obtain information about a point of interest that persists over its lifetime.
- [`MKMapFeatureAnnotation`](mkmapfeatureannotation.md) — A class that describes an annotation element on the map’s display such as a point of interest, territorial boundary, or physical feature.
- [`MKMapFeatureOptions`](mkmapfeatureoptions.md) — A structure you use to tell the map which kinds of features users can interact with.
- [`MKMapItemRequest`](mkmapitemrequest.md) — A utility class you use to request additional information about a map feature.
- [`MKIconStyle`](mkiconstyle.md) — A class you use to customize the annotation view icon of a point of interest (POI) on the map.
- [`MKPointOfInterestCategory`](mkpointofinterestcategory.md) — A point of interest category.
