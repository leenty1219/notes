---
title: "wetDryMix"
path: /documentation/avfaudio/avaudiounitdelay/wetdrymix
url: https://developer.apple.com/documentation/avfaudio/avaudiounitdelay/wetdrymix
kind: property
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+"
---

# wetDryMix

*Instance Property*

The blend of the wet and dry signals.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+

```swift
var wetDryMix: Float { get set }
```

## Discussion

You specify the blend as a percentage. The default value is `100%`. The valid range of values is `0%` through `100%`, where `0%` represents all dry.

## See Also

### Configuring the delay

- [`delayTime`](delaytime.md) — The time for the input signal to reach the output.
- [`feedback`](feedback.md) — The amount of the output signal that feeds back into the delay line.
- [`lowPassCutoff`](lowpasscutoff.md) — The cutoff frequency above which high frequency content rolls off, in hertz.
