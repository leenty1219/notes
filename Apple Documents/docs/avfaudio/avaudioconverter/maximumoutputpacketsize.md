---
title: "maximumOutputPacketSize"
path: /documentation/avfaudio/avaudioconverter/maximumoutputpacketsize
url: https://developer.apple.com/documentation/avfaudio/avaudioconverter/maximumoutputpacketsize
kind: property
module: AVFAudio
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# maximumOutputPacketSize

*Instance Property*

The maximum size of an output packet, in bytes.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var maximumOutputPacketSize: Int { get }
```

## See Also

### Getting audio converter properties

- [`channelMap`](channelmap.md) — An array of integers that indicates which input to derive each output from.
- [`dither`](dither.md) — A Boolean value that indicates whether dither is on.
- [`downmix`](downmix.md) — A Boolean value that indicates whether the framework mixes the channels instead of remapping.
- [`inputFormat`](inputformat.md) — The format of the input audio stream.
- [`outputFormat`](outputformat.md) — The format of the output audio stream.
- [`magicCookie`](magiccookie.md) — An object that contains metadata for encoders and decoders.
