---
title: "velocity"
path: /documentation/avfaudio/avextendednoteonevent/velocity
url: https://developer.apple.com/documentation/avfaudio/avextendednoteonevent/velocity
kind: property
module: AVFAudio
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+"
---

# velocity

*Instance Property*

The MDI velocity.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+

```swift
var velocity: Float { get set }
```

## Discussion

If the instrument in the [`AVMusicTrack`](../avmusictrack.md) destination audio unit supports fractional values, use this to generate precise changes in gain and other values. The valid range of values depend on the destination audio unit, and is usually between `0.0` and `127.0`.

## See Also

### Configuring a note-on event

- [`midiNote`](midinote.md) — The MIDI note number.
- [`instrumentID`](instrumentid.md) — The instrument identifier.
- [`groupID`](groupid.md) — The audio unit channel that handles the event.
- [`duration`](duration.md) — The duration of the event, in beats.
