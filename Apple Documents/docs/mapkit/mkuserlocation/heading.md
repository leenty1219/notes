---
title: "heading"
path: /documentation/mapkit/mkuserlocation/heading
url: https://developer.apple.com/documentation/mapkit/mkuserlocation/heading
kind: property
module: MapKit
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.9+"
---

# heading

*Instance Property*

The heading of the user’s location.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.9+

```swift
var heading: CLHeading? { get }
```

## Discussion

This property is `nil` if the user’s location tracking mode isn’t [`MKUserTrackingMode.followWithHeading`](../mkusertrackingmode/followwithheading.md).

## See Also

### Determining the user’s location

- [`location`](location.md) — The location of the device.
- [`isUpdating`](isupdating.md) — A Boolean value that indicates whether the map view is updating the user’s location.
