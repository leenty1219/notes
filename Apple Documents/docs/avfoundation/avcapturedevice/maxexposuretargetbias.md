---
title: "maxExposureTargetBias"
path: /documentation/avfoundation/avcapturedevice/maxexposuretargetbias
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/maxexposuretargetbias
kind: property
module: AVFoundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# maxExposureTargetBias

*Instance Property*

The maximum supported exposure bias, in exposure value (EV) units.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
var maxExposureTargetBias: Float { get }
```

## See Also

### Adjusting exposure compensation

- [`exposureTargetOffset`](exposuretargetoffset.md) — The metered exposure level’s offset from the target exposure value, in exposure value (EV) units.
- [`exposureTargetBias`](exposuretargetbias.md) — The bias to apply to the target exposure value, in exposure value (EV) units.
- [`minExposureTargetBias`](minexposuretargetbias.md) — The minimum supported exposure bias, in exposure value (EV) units.
- [`currentExposureTargetBias`](currentexposuretargetbias.md) — A special constant that represents the current exposure bias value.
- [`setExposureTargetBias(_:completionHandler:)`](setexposuretargetbias(__completionhandler_)~1afe43.md) — Sets the bias to apply to the target exposure value.
