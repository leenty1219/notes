---
title: "globalTuning"
path: /documentation/avfaudio/avaudiounitsampler/globaltuning
url: https://developer.apple.com/documentation/avfaudio/avaudiounitsampler/globaltuning
kind: property
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+"
---

# globalTuning

*Instance Property*

An adjustment for the tuning of all the played notes.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+

```swift
var globalTuning: Float { get set }
```

## Discussion

The tuning unit is cents, and defaults to `0.0`. The range of valid values is `-2400` to `2400` cents.

## See Also

### Getting and setting sampler values

- [`overallGain`](overallgain.md) — An adjustment for the gain of all the played notes, in decibels.
- [`stereoPan`](stereopan.md) — An adjustment for the stereo panning of all the played notes.
- [`masterGain`](mastergain.md) — An adjustment for the gain of all the played notes, in decibels. *(deprecated)*
