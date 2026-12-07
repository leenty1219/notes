---
title: "isVideoHDRSupported"
path: /documentation/avfoundation/avcapturedevice/format/isvideohdrsupported
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/format/isvideohdrsupported
kind: property
module: AVFoundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# isVideoHDRSupported

*Instance Property*

A Boolean value that indicates whether the format supports high dynamic range streaming.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
var isVideoHDRSupported: Bool { get }
```

## See Also

### Determining video capture support

- [`isAutoVideoFrameRateSupported`](isautovideoframeratesupported.md) — A Boolean value that Indicates whether the format supports performing automatic video frame rate adjustments.
- [`videoSupportedFrameRateRanges`](videosupportedframerateranges.md) — A list of frame rate ranges that a format supports.
- [`AVFrameRateRange`](../../avframeraterange.md) — An immutable type that represents a range of valid frame rates.
- [`isVideoBinned`](isvideobinned.md) — A Boolean value that indicates whether the format produces video data in a binned format.
- [`isMultiCamSupported`](ismulticamsupported.md) — A Boolean value that indicates whether a multi-camera capture session supports this format.
