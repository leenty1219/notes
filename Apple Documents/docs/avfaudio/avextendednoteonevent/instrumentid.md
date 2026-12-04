---
title: "instrumentID"
path: /documentation/avfaudio/avextendednoteonevent/instrumentid
url: https://developer.apple.com/documentation/avfaudio/avextendednoteonevent/instrumentid
kind: property
module: AVFAudio
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+"
---

# instrumentID

*Instance Property*

The instrument identifier.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+

```swift
var instrumentID: UInt32 { get set }
```

## Discussion

Set this value to [`defaultInstrument`](defaultinstrument.md).

## See Also

### Configuring a note-on event

- [`midiNote`](midinote.md) — The MIDI note number.
- [`velocity`](velocity.md) — The MDI velocity.
- [`groupID`](groupid.md) — The audio unit channel that handles the event.
- [`duration`](duration.md) — The duration of the event, in beats.
