---
title: "AVExtendedNoteOnEvent"
path: /documentation/avfaudio/avextendednoteonevent
url: https://developer.apple.com/documentation/avfaudio/avextendednoteonevent
kind: class
module: AVFAudio
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+"
---

# AVExtendedNoteOnEvent

*Class*

An object that represents a custom extension of a MIDI note on event.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+

```swift
class AVExtendedNoteOnEvent
```

## Overview

Use this to allow an app to trigger a custom note on event on one of several Apple audio units that support it. The floating point note and velocity numbers allow for optional fractional control of the note’s runtime properties that the system modulates by those inputs. This event supports the possibility of an audio unit with more than the standard 16 MIDI channels.

## Topics

### Creating a note-on event

- [`init(midiNote:velocity:groupID:duration:)`](avextendednoteonevent/init(midinote_velocity_groupid_duration_)-60hve~7132b3.md) — Creates an event with a MIDI note, velocity, group identifier, and duration.
- [`init(midiNote:velocity:instrumentID:groupID:duration:)`](avextendednoteonevent/init(midinote_velocity_instrumentid_groupid_duration_)-rqr5~abda4d.md) — Creates a note on event with the default instrument.

### Configuring a note-on event

- [`midiNote`](avextendednoteonevent/midinote.md) — The MIDI note number.
- [`velocity`](avextendednoteonevent/velocity.md) — The MDI velocity.
- [`instrumentID`](avextendednoteonevent/instrumentid.md) — The instrument identifier.
- [`groupID`](avextendednoteonevent/groupid.md) — The audio unit channel that handles the event.
- [`duration`](avextendednoteonevent/duration.md) — The duration of the event, in beats.

### Getting the default instrument

- [`defaultInstrument`](avextendednoteonevent/defaultinstrument.md) — A constant that represents the default instrument identifier.

### Initializers

- [`init(MIDINote:velocity:groupID:duration:)`](avextendednoteonevent/init(midinote_velocity_groupid_duration_)-985j8~423ebf.md)
- [`init(MIDINote:velocity:instrumentID:groupID:duration:)`](avextendednoteonevent/init(midinote_velocity_instrumentid_groupid_duration_)-3a40r~2d578d.md)

## Relationships

### Inherits From

- [`AVMusicEvent`](avmusicevent.md) — A base class for the events you associate with a music track.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Handling music events

- [`AVMusicEvent`](avmusicevent.md) — A base class for the events you associate with a music track.
- [`AVMusicUserEvent`](avmusicuserevent.md) — An object that represents a custom user message.
- [`AVParameterEvent`](avparameterevent.md) — An object that represents a parameter event on a music track’s destination.
- [`AVAUPresetEvent`](avaupresetevent.md) — An object that represents a preset load and change on the music track’s destination audio unit.
- [`AVExtendedTempoEvent`](avextendedtempoevent.md) — An object that represents a tempo change to a specific beats-per-minute value.
