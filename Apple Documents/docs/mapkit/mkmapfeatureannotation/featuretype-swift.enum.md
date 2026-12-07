---
title: "MKMapFeatureAnnotation.FeatureType"
path: /documentation/mapkit/mkmapfeatureannotation/featuretype-swift.enum
url: https://developer.apple.com/documentation/mapkit/mkmapfeatureannotation/featuretype-swift.enum
kind: enum
module: MapKit
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, visionOS 1.0+"
---

# MKMapFeatureAnnotation.FeatureType

*Enumeration*

Values that describe the kinds of features visible on the map.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, visionOS 1.0+

```swift
enum FeatureType
```

## Topics

### Kinds of annotations

- [`MKMapFeatureAnnotation.FeatureType.physicalFeature`](featuretype-swift.enum/physicalfeature.md) — A physical feature on the Earth such as a mountain range, river, or ocean basin.
- [`MKMapFeatureAnnotation.FeatureType.pointOfInterest`](featuretype-swift.enum/pointofinterest.md) — A point of interest, such as a museum, cafe, park, or school.
- [`MKMapFeatureAnnotation.FeatureType.territory`](featuretype-swift.enum/territory.md) — A territorial or regional boundary, such as a national border, a state boundary, or a neighborhood.
- [`MKMapFeatureAnnotation.FeatureType.physicalFeature`](featuretype-swift.enum/physicalfeature.md) — A physical feature on the Earth such as a mountain range, river, or ocean basin.
- [`MKMapFeatureAnnotation.FeatureType.pointOfInterest`](featuretype-swift.enum/pointofinterest.md) — A point of interest, such as a museum, cafe, park, or school.
- [`MKMapFeatureAnnotation.FeatureType.territory`](featuretype-swift.enum/territory.md) — A territorial or regional boundary, such as a national border, a state boundary, or a neighborhood.

### Initializers

- [`init(rawValue:)`](featuretype-swift.enum/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Customizing the annotation

- [`featureType`](featuretype-swift.property.md) — The type of map feature this annotation represents.
- [`iconStyle`](iconstyle.md) — The icon style of a feature annotation.
- [`pointOfInterestCategory`](pointofinterestcategory.md) — The feature annotation’s point of interest category.
