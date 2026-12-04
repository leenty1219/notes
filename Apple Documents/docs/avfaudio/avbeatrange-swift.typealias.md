---
title: "AVBeatRange"
path: /documentation/avfaudio/avbeatrange-swift.typealias
url: https://developer.apple.com/documentation/avfaudio/avbeatrange-swift.typealias
kind: typealias
module: AVFAudio
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# AVBeatRange

*Type Alias*

A specific time range within a music track.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
typealias AVBeatRange = _AVBeatRange
```

## Topics

### Range bounds

- [`start`](avbeatrange-swift.typealias/start.md)
- [`length`](avbeatrange-swift.typealias/length.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.

## See Also

### Handling beat range

- [`beats(forHostTime:error:)`](avaudiosequencer/beats(forhosttime_error_)~17d9a9.md) — Gets the beat the system plays at the specified host time.
- [`beats(forSeconds:)`](avaudiosequencer/beats(forseconds_)~e97d39.md) — Gets the beat position (timestamp) for the specified time in the track.
- [`AVMusicTimeStampEndOfTrack`](avmusictimestampendoftrack.md) — A timestamp you use to access all events in a music track through a beat range.
