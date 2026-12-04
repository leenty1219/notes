---
title: "MKMapFeatureOptions"
path: /documentation/mapkit/mkmapfeatureoptions
url: https://developer.apple.com/documentation/mapkit/mkmapfeatureoptions
kind: struct
module: MapKit
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, visionOS 1.0+"
---

# MKMapFeatureOptions

*Structure*

A structure you use to tell the map which kinds of features users can interact with.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, visionOS 1.0+

```swift
struct MKMapFeatureOptions
```

## Topics

### Initializers

- [`init(rawValue:)`](mkmapfeatureoptions/init(rawvalue_)~856649.md) — Creates a new feature option structure with the specified value.

### Selecting interactive map features

- [`physicalFeatures`](mkmapfeatureoptions/physicalfeatures.md) — The option that represents physical map features such as mountain ranges, rivers, and ocean basins.
- [`pointsOfInterest`](mkmapfeatureoptions/pointsofinterest.md) — The option that represents points of interest such as museums, cafes, parks, or schools.
- [`territories`](mkmapfeatureoptions/territories.md) — The option that represents territorial boundaries such as a national border, a state boundary, or a neighborhood.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Points of interest

- [Identifying unique locations with Place IDs](identifying-unique-locations-with-place-ids.md) — Obtain information about a point of interest that persists over its lifetime.
- [`MKMapFeatureAnnotation`](mkmapfeatureannotation.md) — A class that describes an annotation element on the map’s display such as a point of interest, territorial boundary, or physical feature.
- [`MKMapItemRequest`](mkmapitemrequest.md) — A utility class you use to request additional information about a map feature.
- [`MKIconStyle`](mkiconstyle.md) — A class you use to customize the annotation view icon of a point of interest (POI) on the map.
- [`MKPointOfInterestFilter`](mkpointofinterestfilter.md) — A filter that includes or excludes point of interest categories from a map view, local search, or local search completer.
- [`MKPointOfInterestCategory`](mkpointofinterestcategory.md) — A point of interest category.
