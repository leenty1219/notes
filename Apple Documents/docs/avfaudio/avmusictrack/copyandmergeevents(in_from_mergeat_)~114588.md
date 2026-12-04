---
title: "copyAndMergeEvents(in:from:mergeAt:)"
path: /documentation/avfaudio/avmusictrack/copyandmergeevents(in:from:mergeat:)
url: https://developer.apple.com/documentation/avfaudio/avmusictrack/copyandmergeevents(in:from:mergeat:)
kind: method
module: AVFAudio
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+"
---

# copyAndMergeEvents(in:from:mergeAt:)

*Instance Method*

Copies the events from the source track and merges them into the current music track.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+

```swift
func copyAndMergeEvents(in range: AVBeatRange, from sourceTrack: AVMusicTrack, mergeAt mergeStartBeat: AVMusicTimeStamp)
```

## Parameters

- `range`: The range of beats.
- `sourceTrack`: The music track to copy the events from.
- `mergeStartBeat`: The start beat where the copied events merge into.

## Discussion

The system won’t modify events originally at or past the start beat. Copying events from track to track follows the same type-exclusion rules as adding events.

## See Also

### Cutting and copying events

- [`cutEvents(in:)`](cutevents(in_)~1af069.md) — Splices all events in the beat range from the music track.
- [`copyEvents(in:from:insertAt:)`](copyevents(in_from_insertat_)~bc75e0.md) — Copies the events from the source track and splices them into the current music track.
