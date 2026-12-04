---
title: "distanceFilter"
path: /documentation/corelocation/cllocationmanager/distancefilter
url: https://developer.apple.com/documentation/corelocation/cllocationmanager/distancefilter
kind: property
module: Core Location
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# distanceFilter

*Instance Property*

The minimum distance in meters the device must move horizontally before an update event is generated.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var distanceFilter: CLLocationDistance { get set }
```

## Mentioned in

- [Getting the current location of a device](../getting-the-current-location-of-a-device.md)

## Discussion

This location manager measures this relative to the previously delivered location. Specify the value [`kCLDistanceFilterNone`](../kcldistancefilternone.md) to receive notifications for all movements. The default value of this property is [`kCLDistanceFilterNone`](../kcldistancefilternone.md).

Use this property only in conjunction with the Standard location services and not with the Significant-change or Visits services.

### Special Considerations

In iOS, this property is declared as `nonatomic`. In macOS, it is declared as `atomic`.

## See Also

### Specifying distance and accuracy

- [`CLLocationDistanceMax`](../cllocationdistancemax.md) — A constant indicating the maximum distance.
- [`kCLDistanceFilterNone`](../kcldistancefilternone.md) — A constant indicating that all movement should be reported.
- [`CLLocationDistance`](../cllocationdistance.md) — A distance in meters from an existing location.
- [`desiredAccuracy`](desiredaccuracy.md) — The accuracy of the location data that your app wants to receive.
- [`CLLocationAccuracy`](../cllocationaccuracy.md) — The accuracy of a geographical coordinate.
