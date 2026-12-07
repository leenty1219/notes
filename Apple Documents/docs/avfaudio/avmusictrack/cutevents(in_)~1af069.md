---
title: "cutEvents(in:)"
path: /documentation/avfaudio/avmusictrack/cutevents(in:)
url: https://developer.apple.com/documentation/avfaudio/avmusictrack/cutevents(in:)
kind: method
module: AVFAudio
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+"
---

# cutEvents(in:)

*Instance Method*

Splices all events in the beat range from the music track.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+

```swift
func cutEvents(in range: AVBeatRange)
```

## Parameters

- `range`: The range of beats.

## Discussion

All events past the end of the range you specify shift backward by the duration of the range.

## See Also

### Cutting and copying events

- [`copyEvents(in:from:insertAt:)`](copyevents(in_from_insertat_)~bc75e0.md) — Copies the events from the source track and splices them into the current music track.
- [`copyAndMergeEvents(in:from:mergeAt:)`](copyandmergeevents(in_from_mergeat_)~114588.md) — Copies the events from the source track and merges them into the current music track.
