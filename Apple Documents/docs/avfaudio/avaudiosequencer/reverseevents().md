---
title: "reverseEvents()"
path: /documentation/avfaudio/avaudiosequencer/reverseevents()
url: https://developer.apple.com/documentation/avfaudio/avaudiosequencer/reverseevents()
kind: method
module: AVFAudio
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+"
---

# reverseEvents()

*Instance Method*

Reverses the order of all events in all music tracks, including the tempo track.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+

```swift
func reverseEvents()
```

## See Also

### Handling music tracks

- [`AVMusicTrack`](../avmusictrack.md) — A collection of music events that you can offset, set to a muted state, modify independently from other track events, and send to a specified destination.
- [`createAndAppendTrack()`](createandappendtrack().md) — Creates a new music track and appends it to the sequencer’s list.
- [`removeTrack(_:)`](removetrack(__)~a718e4.md) — Removes the music track from the sequencer.
- [`AVMusicTrackLoopCount`](../avmusictrackloopcount.md) — Options that define the number of times a track loops.
