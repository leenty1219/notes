---
title: "isSuspended"
path: /documentation/avfoundation/avcapturedevice/issuspended
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/issuspended
kind: property
module: AVFoundation
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+, visionOS 2.1+"
---

# isSuspended

*Instance Property*

A Boolean value that indicates whether the device is in a suspended state.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+, visionOS 2.1+

```swift
var isSuspended: Bool { get }
```

## Discussion

This property is key-value observable.

## See Also

### Accessing device state

- [`isConnected`](isconnected.md) — A Boolean value that indicates whether a device is currently connected to the system and available for use.
- [`isInUseByAnotherApplication`](isinusebyanotherapplication.md) — A Boolean value that indicates whether another app is using the device.
