---
title: "overlap"
path: /documentation/avfaudio/avaudiounittimepitch/overlap
url: https://developer.apple.com/documentation/avfaudio/avaudiounittimepitch/overlap
kind: property
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+"
---

# overlap

*Instance Property*

The amount of overlap between segments of the input audio signal.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+

```swift
var overlap: Float { get set }
```

## Discussion

A higher value results in fewer artifacts in the output signal. The default value is `8.0`. The range of values is `3.0` to `32.0`.

## See Also

### Adjusting pitch and rate

- [`pitch`](pitch.md) — The amount to use to pitch shift the input signal.
- [`rate`](rate.md) — The playback rate of the input signal.
