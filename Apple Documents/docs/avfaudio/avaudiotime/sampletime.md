---
title: "sampleTime"
path: /documentation/avfaudio/avaudiotime/sampletime
url: https://developer.apple.com/documentation/avfaudio/avaudiotime/sampletime
kind: property
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# sampleTime

*Instance Property*

The time as a number of audio samples that the current audio device tracks.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var sampleTime: AVAudioFramePosition { get }
```

## See Also

### Getting sample rate information

- [`sampleRate`](samplerate.md) — The sampling rate that the sample time property expresses.
- [`isSampleTimeValid`](issampletimevalid.md) — A Boolean value that indicates whether the sample time and sample rate properties are in a valid state.
