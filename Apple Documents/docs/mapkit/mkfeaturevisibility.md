---
title: "MKFeatureVisibility"
path: /documentation/mapkit/mkfeaturevisibility
url: https://developer.apple.com/documentation/mapkit/mkfeaturevisibility
kind: enum
module: MapKit
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 11.0+, tvOS 11.0+, visionOS 1.0+"
---

# MKFeatureVisibility

*Enumeration*

Constants that indicate the visibility of different map features.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 11.0+, tvOS 11.0+, visionOS 1.0+

```swift
enum MKFeatureVisibility
```

## Topics

### Visibility options

- [`MKFeatureVisibility.adaptive`](mkfeaturevisibility/adaptive.md) — A constant indicating that the feature adapts to the current map state.
- [`MKFeatureVisibility.hidden`](mkfeaturevisibility/hidden.md) — A constant indicating that the feature is hidden.
- [`MKFeatureVisibility.visible`](mkfeaturevisibility/visible.md) — A constant indicating that the feature is visible.

### Initializers

- [`init(rawValue:)`](mkfeaturevisibility/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Getting the compass attributes

- [`mapView`](mkcompassbutton/mapview.md) — The map view that provides the heading information for the compass button.
- [`compassVisibility`](mkcompassbutton/compassvisibility.md) — The visibility of the compass button.
