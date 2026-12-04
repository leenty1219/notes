---
title: "applicableEncodeSampleRates"
path: /documentation/avfaudio/avaudioconverter/applicableencodesamplerates
url: https://developer.apple.com/documentation/avfaudio/avaudioconverter/applicableencodesamplerates
kind: property
module: AVFAudio
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# applicableEncodeSampleRates

*Instance Property*

An array of output sample rates that the converter applies according to the current formats and settings, when encoding.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var applicableEncodeSampleRates: [NSNumber]? { get }
```

## Discussion

This property returns `nil` if you’re not encoding.

## See Also

### Getting sample rate properties

- [`sampleRateConverterQuality`](samplerateconverterquality.md) — A sample rate converter algorithm key value.
- [`sampleRateConverterAlgorithm`](samplerateconverteralgorithm.md) — The priming method the sample rate converter or decoder uses.
- [`availableEncodeSampleRates`](availableencodesamplerates.md) — An array of all output sample rates the codec provides when encoding.
