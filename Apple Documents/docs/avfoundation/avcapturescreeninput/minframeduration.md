---
title: "minFrameDuration"
path: /documentation/avfoundation/avcapturescreeninput/minframeduration
url: https://developer.apple.com/documentation/avfoundation/avcapturescreeninput/minframeduration
kind: property
module: AVFoundation
platforms: "macOS 10.7+"
---

# minFrameDuration

*Instance Property*

The screen input’s minimum frame duration.

**Availability:** macOS 10.7+

```swift
var minFrameDuration: CMTime { get set }
```

## Discussion

The `minFrameDuration` is the reciprocal of its maximum frame rate.

You use this property to request a maximum frame rate at which the input produces video frames. The requested rate may not be achievable due to overall bandwidth, so actual frame rates may be lower.

## See Also

### Setting video capture options

- [`cropRect`](croprect.md) — Indicates the bounding rectangle of the screen area to be captured, in pixels.
- [`scaleFactor`](scalefactor.md) — Indicates the factor by which video buffers captured from the screen are to be scaled.
