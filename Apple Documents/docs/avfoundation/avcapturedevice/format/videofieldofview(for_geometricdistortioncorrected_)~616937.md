---
title: "videoFieldOfView(for:geometricDistortionCorrected:)"
path: /documentation/avfoundation/avcapturedevice/format/videofieldofview(for:geometricdistortioncorrected:)
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/format/videofieldofview(for:geometricdistortioncorrected:)
kind: method
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+"
---

# videoFieldOfView(for:geometricDistortionCorrected:)

*Instance Method*

Indicates the horizontal field of view for an aspect ratio, either uncorrected or corrected for geometric distortion.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+

```swift
func videoFieldOfView(for aspectRatio: AVCaptureDevice.AspectRatio, geometricDistortionCorrected: Bool) -> Float
```

## Discussion

A float indicating the field of view for the corresponding [`AVCaptureDevice.AspectRatio`](../aspectratio.md). Set `AVCaptureDevice/geometricDistortionCorrected` to `true` to receive the field of view corrected for geometric distortion. If this device format does not support dynamic aspect ratio, this function returns `0`.

## See Also

### Determining dynamic aspect ratio support

- [`supportedDynamicAspectRatios`](supporteddynamicaspectratios.md) — Indicates the supported aspect ratios for the device format.
