---
title: "init(midiNote:velocity:groupID:duration:)"
path: /documentation/avfaudio/avextendednoteonevent/init(midinote:velocity:groupid:duration:)-60hve
url: https://developer.apple.com/documentation/avfaudio/avextendednoteonevent/init(midinote:velocity:groupid:duration:)-60hve
kind: init
module: AVFAudio
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+"
---

# init(midiNote:velocity:groupID:duration:)

*Initializer*

Creates an event with a MIDI note, velocity, group identifier, and duration.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+

```swift
init(midiNote: Float, velocity: Float, groupID: UInt32, duration: AVMusicTimeStamp)
```

## Parameters

- `midiNote`: The MIDI note number.
- `velocity`: The MIDI velocity.
- `groupID`: The identifier that represents the audio unit channel that handles the event.
- `duration`: The duration of the event, in beats.

## See Also

### Creating a note-on event

- [`init(midiNote:velocity:instrumentID:groupID:duration:)`](init(midinote_velocity_instrumentid_groupid_duration_)-rqr5~abda4d.md) — Creates a note on event with the default instrument.
