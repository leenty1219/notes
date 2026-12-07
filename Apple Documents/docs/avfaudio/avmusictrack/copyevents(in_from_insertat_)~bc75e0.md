---
title: "copyEvents(in:from:insertAt:)"
path: /documentation/avfaudio/avmusictrack/copyevents(in:from:insertat:)
url: https://developer.apple.com/documentation/avfaudio/avmusictrack/copyevents(in:from:insertat:)
kind: method
module: AVFAudio
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+"
---

# copyEvents(in:from:insertAt:)

*Instance Method*

Copies the events from the source track and splices them into the current music track.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+

```swift
func copyEvents(in range: AVBeatRange, from sourceTrack: AVMusicTrack, insertAt insertStartBeat: AVMusicTimeStamp)
```

## Parameters

- `range`: The range of beats.
- `sourceTrack`: The music track to copy the events from.
- `insertStartBeat`: The start beat to splice the events into.

## Discussion

All events originally at or past the insertion beat shift forward by the duration of the copied-in range.

## See Also

### Cutting and copying events

- [`cutEvents(in:)`](cutevents(in_)~1af069.md) — Splices all events in the beat range from the music track.
- [`copyAndMergeEvents(in:from:mergeAt:)`](copyandmergeevents(in_from_mergeat_)~114588.md) — Copies the events from the source track and merges them into the current music track.
