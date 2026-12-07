---
title: "AVMusicTimeStamp"
path: /documentation/avfaudio/avmusictimestamp
url: https://developer.apple.com/documentation/avfaudio/avmusictimestamp
kind: typealias
module: AVFAudio
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# AVMusicTimeStamp

*Type Alias*

A fractional number of beats.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
typealias AVMusicTimeStamp = Double
```

## Discussion

Use this value for all sequencer timeline-related methods. The tempo of the sequence determines the relationship between this value and time (in seconds).

## See Also

### Managing time stamps

- [`hostTime(forBeats:error:)`](avaudiosequencer/hosttime(forbeats_error_)~d8be28.md) — Gets the host time the sequence plays at the specified position.
- [`seconds(forBeats:)`](avaudiosequencer/seconds(forbeats_)~0267e3.md) — Gets the time for the specified beat position (timestamp) in the track, in seconds.
