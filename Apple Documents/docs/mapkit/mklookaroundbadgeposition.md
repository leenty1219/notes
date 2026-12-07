---
title: "MKLookAroundBadgePosition"
path: /documentation/mapkit/mklookaroundbadgeposition
url: https://developer.apple.com/documentation/mapkit/mklookaroundbadgeposition
kind: enum
module: MapKit
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+"
---

# MKLookAroundBadgePosition

*Enumeration*

Constants that control the position of badges on LookAround views.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+

```swift
enum MKLookAroundBadgePosition
```

## Topics

### Badge positions

- [`MKLookAroundBadgePosition.bottomTrailing`](mklookaroundbadgeposition/bottomtrailing.md) — The value that indicates the bottom-right badge position.
- [`MKLookAroundBadgePosition.topLeading`](mklookaroundbadgeposition/topleading.md) — The value that indicates the top-left badge position.
- [`MKLookAroundBadgePosition.topTrailing`](mklookaroundbadgeposition/toptrailing.md) — The value that indicates the top-right badge position.

### Initializers

- [`init(rawValue:)`](mklookaroundbadgeposition/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Customizing the LookAround display

- [`isNavigationEnabled`](mklookaroundviewcontroller/isnavigationenabled.md) — A Boolean value that indicates whether the map’s navigation controls are visible.
- [`pointOfInterestFilter`](mklookaroundviewcontroller/pointofinterestfilter.md) — The filter used to determine the points of interest shown on the map.
- [`showsRoadLabels`](mklookaroundviewcontroller/showsroadlabels.md) — A Boolean value that indicates whether the map display road labels.
- [`badgePosition`](mklookaroundviewcontroller/badgeposition.md) — A value that indicates the badge’s position on the LookAround view.
