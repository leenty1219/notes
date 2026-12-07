---
title: "bitRate"
path: /documentation/avfaudio/avaudioconverter/bitrate
url: https://developer.apple.com/documentation/avfaudio/avaudioconverter/bitrate
kind: property
module: AVFAudio
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# bitRate

*Instance Property*

The bit rate, in bits per second.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var bitRate: Int { get set }
```

## Discussion

This value only applies when encoding.

## See Also

### Getting bit rate properties

- [`applicableEncodeBitRates`](applicableencodebitrates.md) — An array of bit rates the framework applies during encoding according to the current formats and settings.
- [`availableEncodeBitRates`](availableencodebitrates.md) — An array of all bit rates the codec provides when encoding.
- [`availableEncodeChannelLayoutTags`](availableencodechannellayouttags.md) — An array of all output channel layout tags the codec provides when encoding.
- [`bitRateStrategy`](bitratestrategy.md) — A key value constant the framework uses during encoding.
