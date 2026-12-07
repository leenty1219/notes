---
title: "multipleRoutesDetected"
path: /documentation/avfoundation/avroutedetector/multipleroutesdetected
url: https://developer.apple.com/documentation/avfoundation/avroutedetector/multipleroutesdetected
kind: property
module: AVFoundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+"
---

# multipleRoutesDetected

*Instance Property*

A Boolean value that indicates whether the object detects more than one playback route.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+

```swift
var multipleRoutesDetected: Bool { get }
```

## Discussion

The system posts a [`AVRouteDetectorMultipleRoutesDetectedDidChangeNotification`](../avroutedetectormultipleroutesdetecteddidchangenotification.md) notification when this property value changes.

## See Also

### Detecting routes

- [`isRouteDetectionEnabled`](isroutedetectionenabled.md) — A Boolean value that indicates whether route detection is in an enabled state.
- [`AVRouteDetectorMultipleRoutesDetectedDidChange`](../../foundation/nsnotification/name-swift.struct/avroutedetectormultipleroutesdetecteddidchange.md) — A notification the system posts when changes occur to its detected routes.
