---
title: "overallGain"
path: /documentation/avfaudio/avaudiounitsampler/overallgain
url: https://developer.apple.com/documentation/avfaudio/avaudiounitsampler/overallgain
kind: property
module: AVFAudio
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+"
---

# overallGain

*Instance Property*

An adjustment for the gain of all the played notes, in decibels.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+

```swift
var overallGain: Float { get set }
```

## Discussion

The default value is `0.0` dB, and the range of valid values is `-90.0` dB to `12.0` dB.

## See Also

### Getting and setting sampler values

- [`globalTuning`](globaltuning.md) — An adjustment for the tuning of all the played notes.
- [`stereoPan`](stereopan.md) — An adjustment for the stereo panning of all the played notes.
- [`masterGain`](mastergain.md) — An adjustment for the gain of all the played notes, in decibels. *(deprecated)*
