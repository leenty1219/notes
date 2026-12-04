---
title: "geometricDistortionCorrectedVideoFieldOfView"
path: /documentation/avfoundation/avcapturedevice/format/geometricdistortioncorrectedvideofieldofview
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/format/geometricdistortioncorrectedvideofieldofview
kind: property
module: AVFoundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# geometricDistortionCorrectedVideoFieldOfView

*Instance Property*

A horizontal field of view for the format after correction for geometric distortion.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
var geometricDistortionCorrectedVideoFieldOfView: Float { get }
```

## Discussion

If the capture device doesn’t support geometric distortion correction (GDC), the value of this property is equal to the value of [`videoFieldOfView`](videofieldofview.md).

## See Also

### Determining field of view

- [`videoFieldOfView`](videofieldofview.md) — Indicates the format’s horizontal field of view in degrees.
