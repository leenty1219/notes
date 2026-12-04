---
title: "currentWhiteBalanceGains"
path: /documentation/avfoundation/avcapturedevice/currentwhitebalancegains
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/currentwhitebalancegains
kind: property
module: AVFoundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# currentWhiteBalanceGains

*Type Property*

A special constant representing the current white balance setting.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
class let currentWhiteBalanceGains: AVCaptureDevice.WhiteBalanceGains
```

## Discussion

Pass this value to [`setWhiteBalanceModeLocked(with:completionHandler:)`](setwhitebalancemodelocked(with_completionhandler_)~a5cbac.md) to lock white balance gains to their current value (that is, disable automatic white balancing).
