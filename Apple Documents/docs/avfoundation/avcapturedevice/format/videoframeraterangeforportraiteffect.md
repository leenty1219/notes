---
title: "videoFrameRateRangeForPortraitEffect"
path: /documentation/avfoundation/avcapturedevice/format/videoframeraterangeforportraiteffect
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/format/videoframeraterangeforportraiteffect
kind: property
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 17.0+"
---

# videoFrameRateRangeForPortraitEffect

*Instance Property*

The range of frame rates available when Portrait Effect is active.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 17.0+

```swift
var videoFrameRateRangeForPortraitEffect: AVFrameRateRange? { get }
```

## Discussion

Devices may support a limited range of frame rates when Portrait Effect is active. If a device format doesn’t support Portrait Effect, the value of this property is `nil`.

## See Also

### Determining Portrait Effects support

- [`isPortraitEffectSupported`](isportraiteffectsupported.md) — A Boolean value that indicates whether the format supports the Portrait Effect feature.
- [`isPortraitEffectsMatteStillImageDeliverySupported`](isportraiteffectsmattestillimagedeliverysupported.md) — A Boolean indicating whether the device supports portrait matte effects in still-image capture.
