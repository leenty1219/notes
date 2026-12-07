---
title: "isConnected"
path: /documentation/avfoundation/avcontinuitydevice/isconnected
url: https://developer.apple.com/documentation/avfoundation/avcontinuitydevice/isconnected
kind: property
module: AVFoundation
platforms: "tvOS 17.0+"
---

# isConnected

*Instance Property*

A Boolean value that indicates whether you can use the continuity device because it’s connected to the system.

**Availability:** tvOS 17.0+

```swift
var isConnected: Bool { get }
```

## Discussion

The value of the property can change from [`true`](../../swift/true.md) to [`false`](../../swift/false.md), but not the reverse. Instead, the system creates a new [`AVContinuityDevice`](../avcontinuitydevice.md) instance when the same physical device reconnects to the system.
