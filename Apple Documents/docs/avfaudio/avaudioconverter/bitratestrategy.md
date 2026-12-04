---
title: "bitRateStrategy"
path: /documentation/avfaudio/avaudioconverter/bitratestrategy
url: https://developer.apple.com/documentation/avfaudio/avaudioconverter/bitratestrategy
kind: property
module: AVFAudio
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# bitRateStrategy

*Instance Property*

A key value constant the framework uses during encoding.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var bitRateStrategy: String? { get set }
```

## Discussion

This property returns `nil` if you’re not encoding. For information about possible values, see [`AVEncoderBitRateStrategyKey`](../avencoderbitratestrategykey.md).

## See Also

### Getting bit rate properties

- [`applicableEncodeBitRates`](applicableencodebitrates.md) — An array of bit rates the framework applies during encoding according to the current formats and settings.
- [`availableEncodeBitRates`](availableencodebitrates.md) — An array of all bit rates the codec provides when encoding.
- [`availableEncodeChannelLayoutTags`](availableencodechannellayouttags.md) — An array of all output channel layout tags the codec provides when encoding.
- [`bitRate`](bitrate.md) — The bit rate, in bits per second.
