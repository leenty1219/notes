---
title: "stopMonitoring()"
path: /documentation/avfoundation/avcapturesmartframingmonitor/stopmonitoring()
url: https://developer.apple.com/documentation/avfoundation/avcapturesmartframingmonitor/stopmonitoring()
kind: method
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+"
---

# stopMonitoring()

*Instance Method*

Stops monitoring the device’s active scene and making framing recommendations.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+

```swift
func stopMonitoring()
```

## Mentioned in

- [Adopting smart framing in your camera app](../adopting-smart-framing-in-your-camera-app.md)

## Discussion

The monitor’s [`recommendedFraming`](recommendedframing.md) is `nil` when it is not actively running. Call this method to stop actively monitoring the scene and making framing recommendations. You may start monitoring before or after calling [`startRunning()`](../avcapturesession/startrunning().md), and may stop active monitoring without stopping the capture session by calling [`stopMonitoring()`](stopmonitoring().md) at any time.

## See Also

### Managing the life cycle

- [`isMonitoring`](ismonitoring.md) — Yes when the receiver is actively monitoring.
- [`startMonitoring()`](startmonitoring().md) — Begins monitoring the device’s active scene and making framing recommendations.
