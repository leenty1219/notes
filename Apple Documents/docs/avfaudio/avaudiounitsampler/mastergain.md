---
title: "masterGain"
path: /documentation/avfaudio/avaudiounitsampler/mastergain
url: https://developer.apple.com/documentation/avfaudio/avaudiounitsampler/mastergain
kind: property
module: AVFAudio
platforms: "iOS 8.0+ (deprecated 15.0), iPadOS 8.0+ (deprecated 15.0), Mac Catalyst 13.1+ (deprecated 15.0), macOS 10.10+ (deprecated 12.0), tvOS 9.0+ (deprecated 15.0), visionOS 1.0+ (deprecated 1.0)"
---

# masterGain

*Instance Property*

An adjustment for the gain of all the played notes, in decibels.

**Availability:** iOS 8.0+ (deprecated 15.0), iPadOS 8.0+ (deprecated 15.0), Mac Catalyst 13.1+ (deprecated 15.0), macOS 10.10+ (deprecated 12.0), tvOS 9.0+ (deprecated 15.0), visionOS 1.0+ (deprecated 1.0)

```swift
var masterGain: Float { get set }
```

## Discussion

The default value is `0.0` dB, and the range of valid values is `-90.0` dB to `12.0` dB.

## See Also

### Getting and setting sampler values

- [`globalTuning`](globaltuning.md) — An adjustment for the tuning of all the played notes.
- [`overallGain`](overallgain.md) — An adjustment for the gain of all the played notes, in decibels.
- [`stereoPan`](stereopan.md) — An adjustment for the stereo panning of all the played notes.
