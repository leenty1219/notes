---
title: "MKMapType"
path: /documentation/mapkit/mkmaptype
url: https://developer.apple.com/documentation/mapkit/mkmaptype
kind: enum
module: MapKit
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+"
---

# MKMapType

*Enumeration*

The type of map to display.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+

```swift
enum MKMapType
```

## Topics

### Constants

- [`MKMapType.standard`](mkmaptype/standard.md) — A street map that shows the position of all roads and some road names.
- [`MKMapType.satellite`](mkmaptype/satellite.md) — Satellite imagery of the area.
- [`MKMapType.hybrid`](mkmaptype/hybrid.md) — A satellite image of the area with road and road name information layered on top.
- [`MKMapType.satelliteFlyover`](mkmaptype/satelliteflyover.md) — A satellite image of the area with flyover data where available.
- [`MKMapType.hybridFlyover`](mkmaptype/hybridflyover.md) — A hybrid satellite image with flyover data where available.
- [`MKMapType.mutedStandard`](mkmaptype/mutedstandard.md) — A street map where MapKit emphasizes your data over the underlying map details.

### Initializers

- [`init(rawValue:)`](mkmaptype/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Enumerations

- [`MKLocalSearchCompleter.FilterType`](mklocalsearchcompleter/filtertype-swift.enum.md) — Constants indicating the types of search completions to return. *(deprecated)*
- [`MKPinAnnotationColor`](mkpinannotationcolor.md) — The supported colors for pin annotations. *(deprecated)*
