---
title: "AVVideoAppleProRAWBitDepthKey"
path: /documentation/avfoundation/avvideoappleprorawbitdepthkey
url: https://developer.apple.com/documentation/avfoundation/avvideoappleprorawbitdepthkey
kind: var
module: AVFoundation
platforms: "iOS 14.3+, iPadOS 14.3+, Mac Catalyst 14.3+, macOS 11.1+, tvOS 14.3+, visionOS 1.0+, watchOS 7.2+"
---

# AVVideoAppleProRAWBitDepthKey

*Global Variable*

A key to access the Apple ProRAW bit depth.

**Availability:** iOS 14.3+, iPadOS 14.3+, Mac Catalyst 14.3+, macOS 11.1+, tvOS 14.3+, visionOS 1.0+, watchOS 7.2+

```swift
let AVVideoAppleProRAWBitDepthKey: String
```

## Discussion

The value is an integer value from 8 to16 bits.

## See Also

### Compression

- [`AVVideoCompressionPropertiesKey`](avvideocompressionpropertieskey.md) — A key to access the dictionary of compression properties for a video asset.
- [`AVVideoDecompressionPropertiesKey`](avvideodecompressionpropertieskey.md) — The key that indicates the video decompression properties to pass to the video decoder.
- [`AVVideoAverageBitRateKey`](avvideoaveragebitratekey.md) — A key to access the average bit rate—as bits per second—used in compressing video.
- [`AVVideoQualityKey`](avvideoqualitykey.md) — A key to set the JPEG compression quality of the video.
- [`AVVideoMaxKeyFrameIntervalKey`](avvideomaxkeyframeintervalkey.md) — A key to access the maximum interval between keyframes.
- [`AVVideoMaxKeyFrameIntervalDurationKey`](avvideomaxkeyframeintervaldurationkey.md) — A key to access the maximum interval duration between keyframes.
- [`AVVideoAllowFrameReorderingKey`](avvideoallowframereorderingkey.md) — A key to access permission to reorder frames.
