---
title: "MKFeatureDisplayPriority"
path: /documentation/mapkit/mkfeaturedisplaypriority
url: https://developer.apple.com/documentation/mapkit/mkfeaturedisplaypriority
kind: struct
module: MapKit
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+"
---

# MKFeatureDisplayPriority

*Structure*

Constants that indicates the display priority for annotations.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+

```swift
struct MKFeatureDisplayPriority
```

## Topics

### Priorities

- [`required`](mkfeaturedisplaypriority/required.md) — A constant indicating that the item is required.
- [`defaultHigh`](mkfeaturedisplaypriority/defaulthigh.md) — A constant indicating that the item’s display priority is high.
- [`defaultLow`](mkfeaturedisplaypriority/defaultlow.md) — A constant indicating that the item’s display priority is low.

### Creating Feature Display Priorities

- [`init(_:)`](mkfeaturedisplaypriority/init(__)~00a2b9.md) — Creates a feature display priority using the specified floating point value.
- [`init(rawValue:)`](mkfeaturedisplaypriority/init(rawvalue_)~856649.md) — Creates a feature display priority using the specified raw floating point value.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Setting the priority for display

- [`displayPriority`](mkannotationview/displaypriority.md) — The display priority of the annotation view.
- [`zPriority`](mkannotationview/zpriority.md) — The relative importance of the annotation view when in an unselected state with respect to its ordering along the z-axis.
- [`selectedZPriority`](mkannotationview/selectedzpriority.md) — The relative importance of the annotation view when in a selected state with respect to its ordering along the z-axis.
- [`MKAnnotationViewZPriority`](mkannotationviewzpriority.md) — Constants that indicates the priority for ordering overlapping annotation views.
