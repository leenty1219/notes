---
title: "init(midiNote:velocity:instrumentID:groupID:duration:)"
path: /documentation/avfaudio/avextendednoteonevent/init(midinote:velocity:instrumentid:groupid:duration:)-rqr5
url: https://developer.apple.com/documentation/avfaudio/avextendednoteonevent/init(midinote:velocity:instrumentid:groupid:duration:)-rqr5
kind: init
module: AVFAudio
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+"
---

# init(midiNote:velocity:instrumentID:groupID:duration:)

*Initializer*

Creates a note on event with the default instrument.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+

```swift
init(midiNote: Float, velocity: Float, instrumentID: UInt32, groupID: UInt32, duration: AVMusicTimeStamp)
```

## Parameters

- `midiNote`: The MIDI note number.
- `velocity`: The MIDI velocity.
- `instrumentID`: The default instrument.
- `groupID`: The identifier that represents the audio unit channel that handles the event.
- `duration`: The duration of the event, in beats.

## Discussion

Use [`defaultInstrument`](defaultinstrument.md) when you set `instrumentID`.

## See Also

### Creating a note-on event

- [`init(midiNote:velocity:groupID:duration:)`](init(midinote_velocity_groupid_duration_)-60hve~7132b3.md) — Creates an event with a MIDI note, velocity, group identifier, and duration.
