---
title: "AVVideoScalingModeResizeAspectFill"
path: /documentation/avfoundation/avvideoscalingmoderesizeaspectfill
url: https://developer.apple.com/documentation/avfoundation/avvideoscalingmoderesizeaspectfill
kind: var
module: AVFoundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+"
---

# AVVideoScalingModeResizeAspectFill

*Global Variable*

The string identifier for resizing a video to fit the surrounding view’s longer dimension while preserving aspect ratio.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+

```swift
let AVVideoScalingModeResizeAspectFill: String
```

## Discussion

This mode crops the video to fit the destination dimensions, preserving the aspect ratio of the source video.

## See Also

### Scaling mode

- [`AVVideoScalingModeFit`](avvideoscalingmodefit.md) — The string identifier for scaling a video to fit the surrounding view’s dimensions.
- [`AVVideoScalingModeKey`](avvideoscalingmodekey.md) — A key to retrieve the video scaling mode from a dictionary.
- [`AVVideoScalingModeResize`](avvideoscalingmoderesize.md) — The string identifier for resizing a video to fit the surrounding view’s dimensions.
- [`AVVideoScalingModeResizeAspect`](avvideoscalingmoderesizeaspect.md) — The string identifier for resizing a video to its surrounding view’s shorter dimension while preserving its aspect ratio.
