---
title: "clearEvents(in:)"
path: /documentation/avfaudio/avmusictrack/clearevents(in:)
url: https://developer.apple.com/documentation/avfaudio/avmusictrack/clearevents(in:)
kind: method
module: AVFAudio
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+"
---

# clearEvents(in:)

*Instance Method*

Removes all events in the given beat range from the music track.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+

```swift
func clearEvents(in range: AVBeatRange)
```

## Parameters

- `range`: The range of beats.

## Discussion

The system won’t modify the events outside of the range you specify.

## See Also

### Adding and clearing events

- [`addEvent(_:at:)`](addevent(__at_)~940b5f.md) — Adds a music event to a track at the time you specify.
- [`moveEvents(in:by:)`](moveevents(in_by_)~0e3ba9.md) — Moves the beat location of all events in the given beat range by the amount you specify.
