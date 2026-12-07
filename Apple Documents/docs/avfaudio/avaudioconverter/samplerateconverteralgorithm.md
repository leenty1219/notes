---
title: "sampleRateConverterAlgorithm"
path: /documentation/avfaudio/avaudioconverter/samplerateconverteralgorithm
url: https://developer.apple.com/documentation/avfaudio/avaudioconverter/samplerateconverteralgorithm
kind: property
module: AVFAudio
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# sampleRateConverterAlgorithm

*Instance Property*

The priming method the sample rate converter or decoder uses.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var sampleRateConverterAlgorithm: String? { get set }
```

## Topics

### Sample rate algorithms

- [`AVSampleRateConverterAlgorithm_Normal`](../avsamplerateconverteralgorithm_normal.md) — The usual encoder bit rate strategy.
- [`AVSampleRateConverterAlgorithm_MinimumPhase`](../avsamplerateconverteralgorithm_minimumphase.md) — The minimum phase encoder bit rate strategy.
- [`AVSampleRateConverterAlgorithm_Mastering`](../avsamplerateconverteralgorithm_mastering.md) — The mastering encoder bit rate strategy.

## See Also

### Getting sample rate properties

- [`sampleRateConverterQuality`](samplerateconverterquality.md) — A sample rate converter algorithm key value.
- [`applicableEncodeSampleRates`](applicableencodesamplerates.md) — An array of output sample rates that the converter applies according to the current formats and settings, when encoding.
- [`availableEncodeSampleRates`](availableencodesamplerates.md) — An array of all output sample rates the codec provides when encoding.
