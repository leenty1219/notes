---
title: "isPortraitEffectSupported"
path: /documentation/avfoundation/avcapturedevice/format/isportraiteffectsupported
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/format/isportraiteffectsupported
kind: property
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 17.0+"
---

# isPortraitEffectSupported

*Instance Property*

A Boolean value that indicates whether the format supports the Portrait Effect feature.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 17.0+

```swift
var isPortraitEffectSupported: Bool { get }
```

## Discussion

Enabling a Portrait Effect applies a shallow depth-of-field effect to objects in the background. See the [`isPortraitEffectEnabled`](../isportraiteffectenabled.md) property of [`AVCaptureDevice`](../../avcapturedevice.md) for more information.

## See Also

### Determining Portrait Effects support

- [`isPortraitEffectsMatteStillImageDeliverySupported`](isportraiteffectsmattestillimagedeliverysupported.md) — A Boolean indicating whether the device supports portrait matte effects in still-image capture.
- [`videoFrameRateRangeForPortraitEffect`](videoframeraterangeforportraiteffect.md) — The range of frame rates available when Portrait Effect is active.
