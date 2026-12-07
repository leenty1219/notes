---
title: "AVMusicTimeStampEndOfTrack"
path: /documentation/avfaudio/avmusictimestampendoftrack
url: https://developer.apple.com/documentation/avfaudio/avmusictimestampendoftrack
kind: var
module: AVFAudio
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# AVMusicTimeStampEndOfTrack

*Global Variable*

A timestamp you use to access all events in a music track through a beat range.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var AVMusicTimeStampEndOfTrack: Double { get }
```

## Discussion

Pass this value as the length of an [`AVBeatRange`](avbeatrange-c.struct.md) to indicate an end time beyond the last event in the track. This makes it possible to specify a beat range that includes all events starting at a particular time, up to and including the last event.

## See Also

### Handling beat range

- [`beats(forHostTime:error:)`](avaudiosequencer/beats(forhosttime_error_)~17d9a9.md) — Gets the beat the system plays at the specified host time.
- [`beats(forSeconds:)`](avaudiosequencer/beats(forseconds_)~e97d39.md) — Gets the beat position (timestamp) for the specified time in the track.
- [`AVBeatRange`](avbeatrange-swift.typealias.md) — A specific time range within a music track.
