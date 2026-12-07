---
title: "sampleRate"
path: /documentation/avfaudio/avaudiotime/samplerate
url: https://developer.apple.com/documentation/avfaudio/avaudiotime/samplerate
kind: property
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# sampleRate

*Instance Property*

The sampling rate that the sample time property expresses.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var sampleRate: Double { get }
```

## See Also

### Getting sample rate information

- [`sampleTime`](sampletime.md) — The time as a number of audio samples that the current audio device tracks.
- [`isSampleTimeValid`](issampletimevalid.md) — A Boolean value that indicates whether the sample time and sample rate properties are in a valid state.
