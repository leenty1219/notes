---
title: "isAutoVideoFrameRateSupported"
path: /documentation/avfoundation/avcapturedevice/format/isautovideoframeratesupported
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/format/isautovideoframeratesupported
kind: property
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+"
---

# isAutoVideoFrameRateSupported

*Instance Property*

A Boolean value that Indicates whether the format supports performing automatic video frame rate adjustments.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+

```swift
var isAutoVideoFrameRateSupported: Bool { get }
```

## Discussion

This property determines whether you can enable a capture device’s [`isAutoVideoFrameRateEnabled`](../isautovideoframerateenabled.md) property.

## See Also

### Determining video capture support

- [`videoSupportedFrameRateRanges`](videosupportedframerateranges.md) — A list of frame rate ranges that a format supports.
- [`AVFrameRateRange`](../../avframeraterange.md) — An immutable type that represents a range of valid frame rates.
- [`isVideoBinned`](isvideobinned.md) — A Boolean value that indicates whether the format produces video data in a binned format.
- [`isVideoHDRSupported`](isvideohdrsupported.md) — A Boolean value that indicates whether the format supports high dynamic range streaming.
- [`isMultiCamSupported`](ismulticamsupported.md) — A Boolean value that indicates whether a multi-camera capture session supports this format.
