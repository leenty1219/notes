---
title: "availableEncodeSampleRates"
path: /documentation/avfaudio/avaudioconverter/availableencodesamplerates
url: https://developer.apple.com/documentation/avfaudio/avaudioconverter/availableencodesamplerates
kind: property
module: AVFAudio
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# availableEncodeSampleRates

*Instance Property*

An array of all output sample rates the codec provides when encoding.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var availableEncodeSampleRates: [NSNumber]? { get }
```

## Discussion

This property returns `nil` if you’re not encoding.

## See Also

### Getting sample rate properties

- [`sampleRateConverterQuality`](samplerateconverterquality.md) — A sample rate converter algorithm key value.
- [`sampleRateConverterAlgorithm`](samplerateconverteralgorithm.md) — The priming method the sample rate converter or decoder uses.
- [`applicableEncodeSampleRates`](applicableencodesamplerates.md) — An array of output sample rates that the converter applies according to the current formats and settings, when encoding.
