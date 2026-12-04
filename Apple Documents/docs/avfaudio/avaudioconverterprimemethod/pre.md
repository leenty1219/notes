---
title: "AVAudioConverterPrimeMethod.pre"
path: /documentation/avfaudio/avaudioconverterprimemethod/pre
url: https://developer.apple.com/documentation/avfaudio/avaudioconverterprimemethod/pre
kind: case
module: AVFAudio
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# AVAudioConverterPrimeMethod.pre

*Case*

An option to prime with leading and trailing input frames.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
case pre
```

## See Also

### Choosing a priming method

- [`AVAudioConverterPrimeMethod.normal`](normal.md) — An option to prime with trailing (zero latency) frames where the converter assumes the leading frames are silence.
- [`AVAudioConverterPrimeMethod.none`](none.md) — An option to prime the converter assumes leading and trailing frames are silence.
