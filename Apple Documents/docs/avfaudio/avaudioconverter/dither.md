---
title: "dither"
path: /documentation/avfaudio/avaudioconverter/dither
url: https://developer.apple.com/documentation/avfaudio/avaudioconverter/dither
kind: property
module: AVFAudio
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# dither

*Instance Property*

A Boolean value that indicates whether dither is on.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var dither: Bool { get set }
```

## Discussion

This property defaults to `false`. When `true`, the framework determines whether dithering makes sense for the formats and settings.

## See Also

### Getting audio converter properties

- [`channelMap`](channelmap.md) — An array of integers that indicates which input to derive each output from.
- [`downmix`](downmix.md) — A Boolean value that indicates whether the framework mixes the channels instead of remapping.
- [`inputFormat`](inputformat.md) — The format of the input audio stream.
- [`outputFormat`](outputformat.md) — The format of the output audio stream.
- [`magicCookie`](magiccookie.md) — An object that contains metadata for encoders and decoders.
- [`maximumOutputPacketSize`](maximumoutputpacketsize.md) — The maximum size of an output packet, in bytes.
