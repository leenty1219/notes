---
title: "isMonitoring"
path: /documentation/avfoundation/avcapturesmartframingmonitor/ismonitoring
url: https://developer.apple.com/documentation/avfoundation/avcapturesmartframingmonitor/ismonitoring
kind: property
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+"
---

# isMonitoring

*Instance Property*

Yes when the receiver is actively monitoring.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+

```swift
var isMonitoring: Bool { get }
```

## Discussion

See [`startMonitoring()`](startmonitoring().md) and [`stopMonitoring()`](stopmonitoring().md).

## See Also

### Managing the life cycle

- [`startMonitoring()`](startmonitoring().md) — Begins monitoring the device’s active scene and making framing recommendations.
- [`stopMonitoring()`](stopmonitoring().md) — Stops monitoring the device’s active scene and making framing recommendations.
