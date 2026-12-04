---
title: "lowPassCutoff"
path: /documentation/avfaudio/avaudiounitdelay/lowpasscutoff
url: https://developer.apple.com/documentation/avfaudio/avaudiounitdelay/lowpasscutoff
kind: property
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+"
---

# lowPassCutoff

*Instance Property*

The cutoff frequency above which high frequency content rolls off, in hertz.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+

```swift
var lowPassCutoff: Float { get set }
```

## Discussion

The default value is `15000 Hz`. The valid range of values is `10 Hz` through `(sampleRate/2)`.

## See Also

### Configuring the delay

- [`delayTime`](delaytime.md) — The time for the input signal to reach the output.
- [`feedback`](feedback.md) — The amount of the output signal that feeds back into the delay line.
- [`wetDryMix`](wetdrymix.md) — The blend of the wet and dry signals.
