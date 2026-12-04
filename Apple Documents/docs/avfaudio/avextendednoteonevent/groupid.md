---
title: "groupID"
path: /documentation/avfaudio/avextendednoteonevent/groupid
url: https://developer.apple.com/documentation/avfaudio/avextendednoteonevent/groupid
kind: property
module: AVFAudio
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+"
---

# groupID

*Instance Property*

The audio unit channel that handles the event.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+

```swift
var groupID: UInt32 { get set }
```

## Discussion

The valid range of values are between `0` and `15`, but can be higher if the [`AVMusicTrack`](../avmusictrack.md) destination audio unit supports more channels.

## See Also

### Configuring a note-on event

- [`midiNote`](midinote.md) — The MIDI note number.
- [`velocity`](velocity.md) — The MDI velocity.
- [`instrumentID`](instrumentid.md) — The instrument identifier.
- [`duration`](duration.md) — The duration of the event, in beats.
