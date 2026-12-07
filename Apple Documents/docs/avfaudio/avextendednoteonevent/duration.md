---
title: "duration"
path: /documentation/avfaudio/avextendednoteonevent/duration
url: https://developer.apple.com/documentation/avfaudio/avextendednoteonevent/duration
kind: property
module: AVFAudio
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+"
---

# duration

*Instance Property*

The duration of the event, in beats.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+

```swift
var duration: AVMusicTimeStamp { get set }
```

## See Also

### Configuring a note-on event

- [`midiNote`](midinote.md) — The MIDI note number.
- [`velocity`](velocity.md) — The MDI velocity.
- [`instrumentID`](instrumentid.md) — The instrument identifier.
- [`groupID`](groupid.md) — The audio unit channel that handles the event.
