---
title: "isRouteDetectionEnabled"
path: /documentation/avfoundation/avroutedetector/isroutedetectionenabled
url: https://developer.apple.com/documentation/avfoundation/avroutedetector/isroutedetectionenabled
kind: property
module: AVFoundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+"
---

# isRouteDetectionEnabled

*Instance Property*

A Boolean value that indicates whether route detection is in an enabled state.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+

```swift
var isRouteDetectionEnabled: Bool { get set }
```

## Discussion

The default value is [`false`](../../swift/false.md).

> **Note**
>
>  Enabling route detection significantly increases power consumption. Turn it off when you no longer need it.

## See Also

### Detecting routes

- [`multipleRoutesDetected`](multipleroutesdetected.md) — A Boolean value that indicates whether the object detects more than one playback route.
- [`AVRouteDetectorMultipleRoutesDetectedDidChange`](../../foundation/nsnotification/name-swift.struct/avroutedetectormultipleroutesdetecteddidchange.md) — A notification the system posts when changes occur to its detected routes.
