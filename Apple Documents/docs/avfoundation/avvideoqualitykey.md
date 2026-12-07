---
title: "AVVideoQualityKey"
path: /documentation/avfoundation/avvideoqualitykey
url: https://developer.apple.com/documentation/avfoundation/avvideoqualitykey
kind: var
module: AVFoundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+"
---

# AVVideoQualityKey

*Global Variable*

A key to set the JPEG compression quality of the video.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+

```swift
let AVVideoQualityKey: String
```

## Discussion

The corresponding value is an instance of `NSNumber` 0.0-1.0.

## See Also

### Compression

- [`AVVideoCompressionPropertiesKey`](avvideocompressionpropertieskey.md) — A key to access the dictionary of compression properties for a video asset.
- [`AVVideoDecompressionPropertiesKey`](avvideodecompressionpropertieskey.md) — The key that indicates the video decompression properties to pass to the video decoder.
- [`AVVideoAverageBitRateKey`](avvideoaveragebitratekey.md) — A key to access the average bit rate—as bits per second—used in compressing video.
- [`AVVideoMaxKeyFrameIntervalKey`](avvideomaxkeyframeintervalkey.md) — A key to access the maximum interval between keyframes.
- [`AVVideoMaxKeyFrameIntervalDurationKey`](avvideomaxkeyframeintervaldurationkey.md) — A key to access the maximum interval duration between keyframes.
- [`AVVideoAllowFrameReorderingKey`](avvideoallowframereorderingkey.md) — A key to access permission to reorder frames.
- [`AVVideoAppleProRAWBitDepthKey`](avvideoappleprorawbitdepthkey.md) — A key to access the Apple ProRAW bit depth.
