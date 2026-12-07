---
title: "outputFormat"
path: /documentation/avfaudio/avaudioconverter/outputformat
url: https://developer.apple.com/documentation/avfaudio/avaudioconverter/outputformat
kind: property
module: AVFAudio
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# outputFormat

*Instance Property*

The format of the output audio stream.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var outputFormat: AVAudioFormat { get }
```

## See Also

### Getting audio converter properties

- [`channelMap`](channelmap.md) — An array of integers that indicates which input to derive each output from.
- [`dither`](dither.md) — A Boolean value that indicates whether dither is on.
- [`downmix`](downmix.md) — A Boolean value that indicates whether the framework mixes the channels instead of remapping.
- [`inputFormat`](inputformat.md) — The format of the input audio stream.
- [`magicCookie`](magiccookie.md) — An object that contains metadata for encoders and decoders.
- [`maximumOutputPacketSize`](maximumoutputpacketsize.md) — The maximum size of an output packet, in bytes.
