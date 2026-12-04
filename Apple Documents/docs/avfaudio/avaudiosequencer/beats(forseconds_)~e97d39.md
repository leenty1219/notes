---
title: "beats(forSeconds:)"
path: /documentation/avfaudio/avaudiosequencer/beats(forseconds:)
url: https://developer.apple.com/documentation/avfaudio/avaudiosequencer/beats(forseconds:)
kind: method
module: AVFAudio
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+"
---

# beats(forSeconds:)

*Instance Method*

Gets the beat position (timestamp) for the specified time in the track.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+

```swift
func beats(forSeconds seconds: TimeInterval) -> AVMusicTimeStamp
```

## Parameters

- `seconds`: The time to retrieve the beat timestamp for.

## See Also

### Handling beat range

- [`beats(forHostTime:error:)`](beats(forhosttime_error_)~17d9a9.md) — Gets the beat the system plays at the specified host time.
- [`AVMusicTimeStampEndOfTrack`](../avmusictimestampendoftrack.md) — A timestamp you use to access all events in a music track through a beat range.
- [`AVBeatRange`](../avbeatrange-swift.typealias.md) — A specific time range within a music track.
