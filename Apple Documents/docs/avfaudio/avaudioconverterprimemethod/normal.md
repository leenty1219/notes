---
title: "AVAudioConverterPrimeMethod.normal"
path: /documentation/avfaudio/avaudioconverterprimemethod/normal
url: https://developer.apple.com/documentation/avfaudio/avaudioconverterprimemethod/normal
kind: case
module: AVFAudio
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# AVAudioConverterPrimeMethod.normal

*Case*

An option to prime with trailing (zero latency) frames where the converter assumes the leading frames are silence.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
case normal
```

## See Also

### Choosing a priming method

- [`AVAudioConverterPrimeMethod.pre`](pre.md) — An option to prime with leading and trailing input frames.
- [`AVAudioConverterPrimeMethod.none`](none.md) — An option to prime the converter assumes leading and trailing frames are silence.
