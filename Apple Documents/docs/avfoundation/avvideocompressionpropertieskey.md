---
title: "AVVideoCompressionPropertiesKey"
path: /documentation/avfoundation/avvideocompressionpropertieskey
url: https://developer.apple.com/documentation/avfoundation/avvideocompressionpropertieskey
kind: var
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+"
---

# AVVideoCompressionPropertiesKey

*Global Variable*

A key to access the dictionary of compression properties for a video asset.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+

```swift
let AVVideoCompressionPropertiesKey: String
```

## Discussion

The value for this key is an instance of [`NSDictionary`](../foundation/nsdictionary.md). Add entries to this dictionary to manually change bit rate, B-frame delivery, I-frame interval, and codec quality. Querying the [`supportedOutputSettingsKeys(for:)`](avcapturemoviefileoutput/supportedoutputsettingskeys(for_)~0d9092.md) method reveals the keys supported for the current release and configuration.

## See Also

### Compression

- [`AVVideoDecompressionPropertiesKey`](avvideodecompressionpropertieskey.md) — The key that indicates the video decompression properties to pass to the video decoder.
- [`AVVideoAverageBitRateKey`](avvideoaveragebitratekey.md) — A key to access the average bit rate—as bits per second—used in compressing video.
- [`AVVideoQualityKey`](avvideoqualitykey.md) — A key to set the JPEG compression quality of the video.
- [`AVVideoMaxKeyFrameIntervalKey`](avvideomaxkeyframeintervalkey.md) — A key to access the maximum interval between keyframes.
- [`AVVideoMaxKeyFrameIntervalDurationKey`](avvideomaxkeyframeintervaldurationkey.md) — A key to access the maximum interval duration between keyframes.
- [`AVVideoAllowFrameReorderingKey`](avvideoallowframereorderingkey.md) — A key to access permission to reorder frames.
- [`AVVideoAppleProRAWBitDepthKey`](avvideoappleprorawbitdepthkey.md) — A key to access the Apple ProRAW bit depth.
