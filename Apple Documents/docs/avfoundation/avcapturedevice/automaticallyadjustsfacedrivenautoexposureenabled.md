---
title: "automaticallyAdjustsFaceDrivenAutoExposureEnabled"
path: /documentation/avfoundation/avcapturedevice/automaticallyadjustsfacedrivenautoexposureenabled
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/automaticallyadjustsfacedrivenautoexposureenabled
kind: property
module: AVFoundation
platforms: "iOS 15.4+, iPadOS 15.4+, Mac Catalyst 15.4+, tvOS 17.0+"
---

# automaticallyAdjustsFaceDrivenAutoExposureEnabled

*Instance Property*

A Boolean value that indicates whether the device automatically adjusts face-driven autoexposure.

**Availability:** iOS 15.4+, iPadOS 15.4+, Mac Catalyst 15.4+, tvOS 17.0+

```swift
var automaticallyAdjustsFaceDrivenAutoExposureEnabled: Bool { get set }
```

## Discussion

The value of this property defaults to [`true`](../../swift/true.md) for devices that support autoexposure. If your app requires explicitly setting the state of [`isFaceDrivenAutoExposureEnabled`](isfacedrivenautoexposureenabled.md), set this value to [`false`](../../swift/false.md).

To set this property value, you must call the device’s [`lockForConfiguration()`](lockforconfiguration().md) method to obtain exclusive access to configure it. Otherwise, attempting to set a value raises an exception. When you finish configuring the device, call [`unlockForConfiguration()`](unlockforconfiguration().md) to release the lock.

## See Also

### Configuring face-driven automatic exposure

- [`isFaceDrivenAutoExposureEnabled`](isfacedrivenautoexposureenabled.md) — A Boolean value that indicates whether the device has face-driven autoexposure enabled.
