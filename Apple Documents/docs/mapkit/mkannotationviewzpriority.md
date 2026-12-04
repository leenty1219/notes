---
title: "MKAnnotationViewZPriority"
path: /documentation/mapkit/mkannotationviewzpriority
url: https://developer.apple.com/documentation/mapkit/mkannotationviewzpriority
kind: struct
module: MapKit
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+"
---

# MKAnnotationViewZPriority

*Structure*

Constants that indicates the priority for ordering overlapping annotation views.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+

```swift
struct MKAnnotationViewZPriority
```

## Topics

### Priorities

- [`defaultSelected`](mkannotationviewzpriority/defaultselected.md) — The default view overlapping priority for a selected view.
- [`defaultUnselected`](mkannotationviewzpriority/defaultunselected.md) — The default view overlapping priority for an unselected view.
- [`max`](mkannotationviewzpriority/max.md) — The maximum allowed priority for overlapping views.
- [`min`](mkannotationviewzpriority/min.md) — The minimum allowed priority for overlapping views.

### Initializers

- [`init(_:)`](mkannotationviewzpriority/init(__)~00a2b9.md) — Creates an overlapping priority from the value.
- [`init(rawValue:)`](mkannotationviewzpriority/init(rawvalue_)~856649.md) — Creates an overlapping priority from the value.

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
- [`MKFeatureDisplayPriority`](mkfeaturedisplaypriority.md) — Constants that indicates the display priority for annotations.
- [`zPriority`](mkannotationview/zpriority.md) — The relative importance of the annotation view when in an unselected state with respect to its ordering along the z-axis.
- [`selectedZPriority`](mkannotationview/selectedzpriority.md) — The relative importance of the annotation view when in a selected state with respect to its ordering along the z-axis.
