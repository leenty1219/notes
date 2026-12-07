---
title: "delayTime"
path: /documentation/avfaudio/avaudiounitdelay/delaytime
url: https://developer.apple.com/documentation/avfaudio/avaudiounitdelay/delaytime
kind: property
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+"
---

# delayTime

*Instance Property*

The time for the input signal to reach the output.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+

```swift
var delayTime: TimeInterval { get set }
```

## Discussion

You specify the delay in seconds. The default value is `1`. The valid range of values is `0` to `2` seconds.

## See Also

### Configuring the delay

- [`feedback`](feedback.md) — The amount of the output signal that feeds back into the delay line.
- [`lowPassCutoff`](lowpasscutoff.md) — The cutoff frequency above which high frequency content rolls off, in hertz.
- [`wetDryMix`](wetdrymix.md) — The blend of the wet and dry signals.
