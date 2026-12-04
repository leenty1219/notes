---
title: "applicableEncodeBitRates"
path: /documentation/avfaudio/avaudioconverter/applicableencodebitrates
url: https://developer.apple.com/documentation/avfaudio/avaudioconverter/applicableencodebitrates
kind: property
module: AVFAudio
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# applicableEncodeBitRates

*Instance Property*

An array of bit rates the framework applies during encoding according to the current formats and settings.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var applicableEncodeBitRates: [NSNumber]? { get }
```

## Discussion

This property returns `nil` if you’re not encoding.

## See Also

### Getting bit rate properties

- [`availableEncodeBitRates`](availableencodebitrates.md) — An array of all bit rates the codec provides when encoding.
- [`availableEncodeChannelLayoutTags`](availableencodechannellayouttags.md) — An array of all output channel layout tags the codec provides when encoding.
- [`bitRate`](bitrate.md) — The bit rate, in bits per second.
- [`bitRateStrategy`](bitratestrategy.md) — A key value constant the framework uses during encoding.
