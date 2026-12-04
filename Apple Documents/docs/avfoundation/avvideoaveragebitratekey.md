---
title: "AVVideoAverageBitRateKey"
path: /documentation/avfoundation/avvideoaveragebitratekey
url: https://developer.apple.com/documentation/avfoundation/avvideoaveragebitratekey
kind: var
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+"
---

# AVVideoAverageBitRateKey

*Global Variable*

A key to access the average bit rate—as bits per second—used in compressing video.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+

```swift
let AVVideoAverageBitRateKey: String
```

## Discussion

The value for this key is an instance of `NSNumber`.

## See Also

### Compression

- [`AVVideoCompressionPropertiesKey`](avvideocompressionpropertieskey.md) — A key to access the dictionary of compression properties for a video asset.
- [`AVVideoDecompressionPropertiesKey`](avvideodecompressionpropertieskey.md) — The key that indicates the video decompression properties to pass to the video decoder.
- [`AVVideoQualityKey`](avvideoqualitykey.md) — A key to set the JPEG compression quality of the video.
- [`AVVideoMaxKeyFrameIntervalKey`](avvideomaxkeyframeintervalkey.md) — A key to access the maximum interval between keyframes.
- [`AVVideoMaxKeyFrameIntervalDurationKey`](avvideomaxkeyframeintervaldurationkey.md) — A key to access the maximum interval duration between keyframes.
- [`AVVideoAllowFrameReorderingKey`](avvideoallowframereorderingkey.md) — A key to access permission to reorder frames.
- [`AVVideoAppleProRAWBitDepthKey`](avvideoappleprorawbitdepthkey.md) — A key to access the Apple ProRAW bit depth.
