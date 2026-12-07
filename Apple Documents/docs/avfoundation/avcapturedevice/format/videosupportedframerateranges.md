---
title: "videoSupportedFrameRateRanges"
path: /documentation/avfoundation/avcapturedevice/format/videosupportedframerateranges
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/format/videosupportedframerateranges
kind: property
module: AVFoundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+, visionOS 1.0+"
---

# videoSupportedFrameRateRanges

*Instance Property*

A list of frame rate ranges that a format supports.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+, visionOS 1.0+

```swift
var videoSupportedFrameRateRanges: [AVFrameRateRange] { get }
```

## Discussion

The value is an array of [`AVFrameRateRange`](../../avframeraterange.md) objects, one for each of the format’s supported video frame rate ranges.

## See Also

### Determining video capture support

- [`isAutoVideoFrameRateSupported`](isautovideoframeratesupported.md) — A Boolean value that Indicates whether the format supports performing automatic video frame rate adjustments.
- [`AVFrameRateRange`](../../avframeraterange.md) — An immutable type that represents a range of valid frame rates.
- [`isVideoBinned`](isvideobinned.md) — A Boolean value that indicates whether the format produces video data in a binned format.
- [`isVideoHDRSupported`](isvideohdrsupported.md) — A Boolean value that indicates whether the format supports high dynamic range streaming.
- [`isMultiCamSupported`](ismulticamsupported.md) — A Boolean value that indicates whether a multi-camera capture session supports this format.
