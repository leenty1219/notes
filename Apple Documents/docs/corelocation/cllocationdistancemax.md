---
title: "CLLocationDistanceMax"
path: /documentation/corelocation/cllocationdistancemax
url: https://developer.apple.com/documentation/corelocation/cllocationdistancemax
kind: var
module: Core Location
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CLLocationDistanceMax

*Global Variable*

A constant indicating the maximum distance.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
let CLLocationDistanceMax: CLLocationDistance
```

## Discussion

When scheduling deferred updates, you can use this constant to indicate that a new update should be triggered only after the device moves a significantly large distance.

## See Also

### Specifying distance and accuracy

- [`distanceFilter`](cllocationmanager/distancefilter.md) — The minimum distance in meters the device must move horizontally before an update event is generated.
- [`kCLDistanceFilterNone`](kcldistancefilternone.md) — A constant indicating that all movement should be reported.
- [`CLLocationDistance`](cllocationdistance.md) — A distance in meters from an existing location.
- [`desiredAccuracy`](cllocationmanager/desiredaccuracy.md) — The accuracy of the location data that your app wants to receive.
- [`CLLocationAccuracy`](cllocationaccuracy.md) — The accuracy of a geographical coordinate.
