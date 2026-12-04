---
title: "offsetTime"
path: /documentation/avfaudio/avmusictrack/offsettime
url: https://developer.apple.com/documentation/avfaudio/avmusictrack/offsettime
kind: property
module: AVFAudio
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+"
---

# offsetTime

*Instance Property*

The offset of the track’s start time, in beats.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+

```swift
var offsetTime: AVMusicTimeStamp { get set }
```

## Discussion

By default, this value is `0`.

## See Also

### Configuring music track properties

- [`isMuted`](ismuted.md) — A Boolean value that indicates whether the track is in a muted state.
- [`isSoloed`](issoloed.md) — A Boolean value that indicates whether the track is in a soloed state.
- [`timeResolution`](timeresolution.md) — The time resolution value for the sequence, in ticks (pulses) per quarter note.
- [`usesAutomatedParameters`](usesautomatedparameters.md) — A Boolean value that indicates whether the track is an automation track.
