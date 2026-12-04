---
title: "videoMaxScaleAndCropFactor"
path: /documentation/avfoundation/avcaptureconnection/videomaxscaleandcropfactor
url: https://developer.apple.com/documentation/avfoundation/avcaptureconnection/videomaxscaleandcropfactor
kind: property
module: AVFoundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# videoMaxScaleAndCropFactor

*Instance Property*

The connection’s maximum video scale and crop factor.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
var videoMaxScaleAndCropFactor: CGFloat { get }
```

## Discussion

The value defines the largest value you can set the [`videoScaleAndCropFactor`](videoscaleandcropfactor.md) property to, which only applies to a video connection.

## See Also

### Scaling a video

- [`videoScaleAndCropFactor`](videoscaleandcropfactor.md) — The current scale and crop factor the video output uses.
