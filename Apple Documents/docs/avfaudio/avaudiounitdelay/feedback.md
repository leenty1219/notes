---
title: "feedback"
path: /documentation/avfaudio/avaudiounitdelay/feedback
url: https://developer.apple.com/documentation/avfaudio/avaudiounitdelay/feedback
kind: property
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+"
---

# feedback

*Instance Property*

The amount of the output signal that feeds back into the delay line.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+

```swift
var feedback: Float { get set }
```

## Discussion

You specify the feedback as a percentage. The default value is `50%`. The valid range of values is `-100%` to `100%`.

## See Also

### Configuring the delay

- [`delayTime`](delaytime.md) — The time for the input signal to reach the output.
- [`lowPassCutoff`](lowpasscutoff.md) — The cutoff frequency above which high frequency content rolls off, in hertz.
- [`wetDryMix`](wetdrymix.md) — The blend of the wet and dry signals.
