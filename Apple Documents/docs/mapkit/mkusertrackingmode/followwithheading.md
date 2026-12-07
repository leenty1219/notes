---
title: "MKUserTrackingMode.followWithHeading"
path: /documentation/mapkit/mkusertrackingmode/followwithheading
url: https://developer.apple.com/documentation/mapkit/mkusertrackingmode/followwithheading
kind: case
module: MapKit
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+"
---

# MKUserTrackingMode.followWithHeading

*Case*

The map follows the user’s location and rotates when the heading changes.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+

```swift
case followWithHeading
```

## Discussion

This mode requires the device to have an available magnetometer. This mode isn’t available for compatible iPad or iPhone apps running in visionOS.

## See Also

### Constants

- [`MKUserTrackingMode.none`](none.md) — The map doesn’t follow the user’s location.
- [`MKUserTrackingMode.follow`](follow.md) — The map follows the user location.
