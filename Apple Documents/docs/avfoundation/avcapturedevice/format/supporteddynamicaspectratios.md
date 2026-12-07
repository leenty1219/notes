---
title: "supportedDynamicAspectRatios"
path: /documentation/avfoundation/avcapturedevice/format/supporteddynamicaspectratios
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/format/supporteddynamicaspectratios
kind: property
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+"
---

# supportedDynamicAspectRatios

*Instance Property*

Indicates the supported aspect ratios for the device format.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+

```swift
var supportedDynamicAspectRatios: [AVCaptureDevice.AspectRatio] { get }
```

## Discussion

An array that describes the aspect ratios that are supported for this format. If this device format does not support dynamic aspect ratio, this property returns an empty array.

## See Also

### Determining dynamic aspect ratio support

- [`videoFieldOfView(for:geometricDistortionCorrected:)`](videofieldofview(for_geometricdistortioncorrected_)~616937.md) — Indicates the horizontal field of view for an aspect ratio, either uncorrected or corrected for geometric distortion.
