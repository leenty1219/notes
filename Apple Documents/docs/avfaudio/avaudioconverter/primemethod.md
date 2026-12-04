---
title: "primeMethod"
path: /documentation/avfaudio/avaudioconverter/primemethod
url: https://developer.apple.com/documentation/avfaudio/avaudioconverter/primemethod
kind: property
module: AVFAudio
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# primeMethod

*Instance Property*

The priming method the sample rate converter or decoder uses.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var primeMethod: AVAudioConverterPrimeMethod { get set }
```

## See Also

### Getting priming information

- [`primeInfo`](primeinfo.md) — The number of priming frames the converter uses.
- [`AVAudioConverterPrimeInfo`](../avaudioconverterprimeinfo.md) — Priming information for audio conversion.
- [`AVAudioConverterPrimeMethod`](../avaudioconverterprimemethod.md) — Options for the prime method property.
