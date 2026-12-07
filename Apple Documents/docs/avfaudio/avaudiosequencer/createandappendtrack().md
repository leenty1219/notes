---
title: "createAndAppendTrack()"
path: /documentation/avfaudio/avaudiosequencer/createandappendtrack()
url: https://developer.apple.com/documentation/avfaudio/avaudiosequencer/createandappendtrack()
kind: method
module: AVFAudio
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+"
---

# createAndAppendTrack()

*Instance Method*

Creates a new music track and appends it to the sequencer’s list.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+

```swift
func createAndAppendTrack() -> AVMusicTrack
```

## Return Value

A new music track appended to the sequencer.

## See Also

### Handling music tracks

- [`AVMusicTrack`](../avmusictrack.md) — A collection of music events that you can offset, set to a muted state, modify independently from other track events, and send to a specified destination.
- [`reverseEvents()`](reverseevents().md) — Reverses the order of all events in all music tracks, including the tempo track.
- [`removeTrack(_:)`](removetrack(__)~a718e4.md) — Removes the music track from the sequencer.
- [`AVMusicTrackLoopCount`](../avmusictrackloopcount.md) — Options that define the number of times a track loops.
