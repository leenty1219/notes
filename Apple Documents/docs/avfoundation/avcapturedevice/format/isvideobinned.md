---
title: "isVideoBinned"
path: /documentation/avfoundation/avcapturedevice/format/isvideobinned
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/format/isvideobinned
kind: property
module: AVFoundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# isVideoBinned

*Instance Property*

A Boolean value that indicates whether the format produces video data in a binned format.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
var isVideoBinned: Bool { get }
```

## Discussion

Binning is a pixel-combining process which can result in greater low light sensitivity at the cost of reduced resolution.

## See Also

### Determining video capture support

- [`isAutoVideoFrameRateSupported`](isautovideoframeratesupported.md) — A Boolean value that Indicates whether the format supports performing automatic video frame rate adjustments.
- [`videoSupportedFrameRateRanges`](videosupportedframerateranges.md) — A list of frame rate ranges that a format supports.
- [`AVFrameRateRange`](../../avframeraterange.md) — An immutable type that represents a range of valid frame rates.
- [`isVideoHDRSupported`](isvideohdrsupported.md) — A Boolean value that indicates whether the format supports high dynamic range streaming.
- [`isMultiCamSupported`](ismulticamsupported.md) — A Boolean value that indicates whether a multi-camera capture session supports this format.
