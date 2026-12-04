---
title: "removeTrack(_:)"
path: /documentation/avfaudio/avaudiosequencer/removetrack(_:)
url: https://developer.apple.com/documentation/avfaudio/avaudiosequencer/removetrack(_:)
kind: method
module: AVFAudio
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+"
---

# removeTrack(_:)

*Instance Method*

Removes the music track from the sequencer.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+

```swift
func removeTrack(_ track: AVMusicTrack) -> Bool
```

## Parameters

- `track`: The music track to remove.

## Return Value

A Boolean value that indicates whether the call succeeds.

## Discussion

This method doesn’t destroy the method track since you can reuse it.

## See Also

### Handling music tracks

- [`AVMusicTrack`](../avmusictrack.md) — A collection of music events that you can offset, set to a muted state, modify independently from other track events, and send to a specified destination.
- [`createAndAppendTrack()`](createandappendtrack().md) — Creates a new music track and appends it to the sequencer’s list.
- [`reverseEvents()`](reverseevents().md) — Reverses the order of all events in all music tracks, including the tempo track.
- [`AVMusicTrackLoopCount`](../avmusictrackloopcount.md) — Options that define the number of times a track loops.
