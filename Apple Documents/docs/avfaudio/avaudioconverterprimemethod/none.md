---
title: "AVAudioConverterPrimeMethod.none"
path: /documentation/avfaudio/avaudioconverterprimemethod/none
url: https://developer.apple.com/documentation/avfaudio/avaudioconverterprimemethod/none
kind: case
module: AVFAudio
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# AVAudioConverterPrimeMethod.none

*Case*

An option to prime the converter assumes leading and trailing frames are silence.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
case none
```

## See Also

### Choosing a priming method

- [`AVAudioConverterPrimeMethod.pre`](pre.md) — An option to prime with leading and trailing input frames.
- [`AVAudioConverterPrimeMethod.normal`](normal.md) — An option to prime with trailing (zero latency) frames where the converter assumes the leading frames are silence.
