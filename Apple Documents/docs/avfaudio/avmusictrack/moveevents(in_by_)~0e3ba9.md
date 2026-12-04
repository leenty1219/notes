---
title: "moveEvents(in:by:)"
path: /documentation/avfaudio/avmusictrack/moveevents(in:by:)
url: https://developer.apple.com/documentation/avfaudio/avmusictrack/moveevents(in:by:)
kind: method
module: AVFAudio
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+"
---

# moveEvents(in:by:)

*Instance Method*

Moves the beat location of all events in the given beat range by the amount you specify.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+

```swift
func moveEvents(in range: AVBeatRange, by beatAmount: AVMusicTimeStamp)
```

## Parameters

- `range`: The range of beats.
- `beatAmount`: The amount of beats to shift each event.

## See Also

### Adding and clearing events

- [`addEvent(_:at:)`](addevent(__at_)~940b5f.md) — Adds a music event to a track at the time you specify.
- [`clearEvents(in:)`](clearevents(in_)~53df73.md) — Removes all events in the given beat range from the music track.
