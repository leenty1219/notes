---
title: "sampleRateConverterQuality"
path: /documentation/avfaudio/avaudioconverter/samplerateconverterquality
url: https://developer.apple.com/documentation/avfaudio/avaudioconverter/samplerateconverterquality
kind: property
module: AVFAudio
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# sampleRateConverterQuality

*Instance Property*

A sample rate converter algorithm key value.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var sampleRateConverterQuality: Int { get set }
```

## Discussion

For information about possible key values, see [`AVSampleRateConverterAlgorithmKey`](../avsamplerateconverteralgorithmkey.md).

## See Also

### Getting sample rate properties

- [`sampleRateConverterAlgorithm`](samplerateconverteralgorithm.md) — The priming method the sample rate converter or decoder uses.
- [`applicableEncodeSampleRates`](applicableencodesamplerates.md) — An array of output sample rates that the converter applies according to the current formats and settings, when encoding.
- [`availableEncodeSampleRates`](availableencodesamplerates.md) — An array of all output sample rates the codec provides when encoding.
