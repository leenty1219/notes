---
title: "videoFieldOfView"
path: /documentation/avfoundation/avcapturedevice/format/videofieldofview
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/format/videofieldofview
kind: property
module: AVFoundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# videoFieldOfView

*Instance Property*

Indicates the format’s horizontal field of view in degrees.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
var videoFieldOfView: Float { get }
```

## Discussion

Returns zero if the format’s field of view is unknown.

## See Also

### Determining field of view

- [`geometricDistortionCorrectedVideoFieldOfView`](geometricdistortioncorrectedvideofieldofview.md) — A horizontal field of view for the format after correction for geometric distortion.
