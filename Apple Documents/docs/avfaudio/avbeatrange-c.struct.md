---
title: "AVBeatRange"
path: /documentation/avfaudio/avbeatrange-c.struct
url: https://developer.apple.com/documentation/avfaudio/avbeatrange-c.struct
kind: struct
module: AVFAudio
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# AVBeatRange

*Structure*

A specific time range within a music track.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```occ
typedef struct _AVBeatRange { ... } AVBeatRange;
```

## Topics

### Creating a beat range

- [`AVMakeBeatRange(_:_:)`](avmakebeatrange(____)~ba9d50.md) — Creates a beat range with the specified start time and length.

### Inspecting a range

- [`length`](avbeatrange-c.struct/length.md)
- [`start`](avbeatrange-c.struct/start.md)

## See Also

### Handling beat range

- [`beats(forHostTime:error:)`](avaudiosequencer/beats(forhosttime_error_)~17d9a9.md) — Gets the beat the system plays at the specified host time.
- [`beats(forSeconds:)`](avaudiosequencer/beats(forseconds_)~e97d39.md) — Gets the beat position (timestamp) for the specified time in the track.
- [`AVMusicTimeStampEndOfTrack`](avmusictimestampendoftrack.md) — A timestamp you use to access all events in a music track through a beat range.
