---
title: "currentExposureTargetBias"
path: /documentation/avfoundation/avcapturedevice/currentexposuretargetbias
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/currentexposuretargetbias
kind: property
module: AVFoundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# currentExposureTargetBias

*Type Property*

A special constant that represents the current exposure bias value.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
class let currentExposureTargetBias: Float
```

## Discussion

Pass this value to the [`setExposureTargetBias(_:completionHandler:)`](setexposuretargetbias(__completionhandler_)~1afe43.md) method to lock exposure bias to its current value, which disables autoexposure.

## See Also

### Adjusting exposure compensation

- [`exposureTargetOffset`](exposuretargetoffset.md) — The metered exposure level’s offset from the target exposure value, in exposure value (EV) units.
- [`exposureTargetBias`](exposuretargetbias.md) — The bias to apply to the target exposure value, in exposure value (EV) units.
- [`minExposureTargetBias`](minexposuretargetbias.md) — The minimum supported exposure bias, in exposure value (EV) units.
- [`maxExposureTargetBias`](maxexposuretargetbias.md) — The maximum supported exposure bias, in exposure value (EV) units.
- [`setExposureTargetBias(_:completionHandler:)`](setexposuretargetbias(__completionhandler_)~1afe43.md) — Sets the bias to apply to the target exposure value.
