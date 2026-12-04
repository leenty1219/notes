---
title: "AVVideoDecompressionPropertiesKey"
path: /documentation/avfoundation/avvideodecompressionpropertieskey
url: https://developer.apple.com/documentation/avfoundation/avvideodecompressionpropertieskey
kind: var
module: AVFoundation
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 10.13+, tvOS 26.4+, visionOS 1.0+, watchOS 26.4+"
---

# AVVideoDecompressionPropertiesKey

*Global Variable*

The key that indicates the video decompression properties to pass to the video decoder.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 10.13+, tvOS 26.4+, visionOS 1.0+, watchOS 26.4+

```swift
let AVVideoDecompressionPropertiesKey: String
```

## Discussion

The value for this key is specified as an [`NSDictionary`](../foundation/nsdictionary.md) object containing other keys to pass to the video decoder.

## See Also

### Compression

- [`AVVideoCompressionPropertiesKey`](avvideocompressionpropertieskey.md) — A key to access the dictionary of compression properties for a video asset.
- [`AVVideoAverageBitRateKey`](avvideoaveragebitratekey.md) — A key to access the average bit rate—as bits per second—used in compressing video.
- [`AVVideoQualityKey`](avvideoqualitykey.md) — A key to set the JPEG compression quality of the video.
- [`AVVideoMaxKeyFrameIntervalKey`](avvideomaxkeyframeintervalkey.md) — A key to access the maximum interval between keyframes.
- [`AVVideoMaxKeyFrameIntervalDurationKey`](avvideomaxkeyframeintervaldurationkey.md) — A key to access the maximum interval duration between keyframes.
- [`AVVideoAllowFrameReorderingKey`](avvideoallowframereorderingkey.md) — A key to access permission to reorder frames.
- [`AVVideoAppleProRAWBitDepthKey`](avvideoappleprorawbitdepthkey.md) — A key to access the Apple ProRAW bit depth.
