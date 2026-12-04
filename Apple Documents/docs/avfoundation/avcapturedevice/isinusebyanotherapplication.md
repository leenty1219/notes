---
title: "isInUseByAnotherApplication"
path: /documentation/avfoundation/avcapturedevice/isinusebyanotherapplication
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/isinusebyanotherapplication
kind: property
module: AVFoundation
platforms: "Mac Catalyst 14.0+, macOS 10.7+"
---

# isInUseByAnotherApplication

*Instance Property*

A Boolean value that indicates whether another app is using the device.

**Availability:** Mac Catalyst 14.0+, macOS 10.7+

```swift
var isInUseByAnotherApplication: Bool { get }
```

## Discussion

This property is key-value observable.

## See Also

### Accessing device state

- [`isConnected`](isconnected.md) — A Boolean value that indicates whether a device is currently connected to the system and available for use.
- [`isSuspended`](issuspended.md) — A Boolean value that indicates whether the device is in a suspended state.
