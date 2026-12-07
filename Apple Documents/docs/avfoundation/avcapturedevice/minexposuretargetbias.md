---
title: "minExposureTargetBias"
path: /documentation/avfoundation/avcapturedevice/minexposuretargetbias
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/minexposuretargetbias
kind: property
module: AVFoundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# minExposureTargetBias

*Instance Property*

The minimum supported exposure bias, in exposure value (EV) units.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
var minExposureTargetBias: Float { get }
```

## See Also

### Adjusting exposure compensation

- [`exposureTargetOffset`](exposuretargetoffset.md) — The metered exposure level’s offset from the target exposure value, in exposure value (EV) units.
- [`exposureTargetBias`](exposuretargetbias.md) — The bias to apply to the target exposure value, in exposure value (EV) units.
- [`maxExposureTargetBias`](maxexposuretargetbias.md) — The maximum supported exposure bias, in exposure value (EV) units.
- [`currentExposureTargetBias`](currentexposuretargetbias.md) — A special constant that represents the current exposure bias value.
- [`setExposureTargetBias(_:completionHandler:)`](setexposuretargetbias(__completionhandler_)~1afe43.md) — Sets the bias to apply to the target exposure value.
