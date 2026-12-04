---
title: "rate"
path: /documentation/avfaudio/avaudiounittimepitch/rate
url: https://developer.apple.com/documentation/avfaudio/avaudiounittimepitch/rate
kind: property
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+"
---

# rate

*Instance Property*

The playback rate of the input signal.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+

```swift
var rate: Float { get set }
```

## Discussion

The default value is 1.0. The range of supported values is `1/32` to `32.0`.

## See Also

### Adjusting pitch and rate

- [`overlap`](overlap.md) — The amount of overlap between segments of the input audio signal.
- [`pitch`](pitch.md) — The amount to use to pitch shift the input signal.
