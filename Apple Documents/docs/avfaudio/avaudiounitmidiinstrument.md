---
title: "AVAudioUnitMIDIInstrument"
path: /documentation/avfaudio/avaudiounitmidiinstrument
url: https://developer.apple.com/documentation/avfaudio/avaudiounitmidiinstrument
kind: class
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+"
---

# AVAudioUnitMIDIInstrument

*Class*

An object that represents music devices or remote instruments.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+

```swift
class AVAudioUnitMIDIInstrument
```

## Overview

Use an [`AVAudioUnitMIDIInstrument`](avaudiounitmidiinstrument.md) in a chain that processes real-time (live) input and has the general concept of music events; for example, notes.

## Topics

### Creating a MIDI instrument

- [`init(audioComponentDescription:)`](avaudiounitmidiinstrument/init(audiocomponentdescription_)~577010.md) — Creates a MIDI instrument audio unit with the component description you specify.

### Sending MIDI events

- [`sendController(_:withValue:onChannel:)`](avaudiounitmidiinstrument/sendcontroller(__withvalue_onchannel_)~0fdf2d.md) — Sends a MIDI controller event to the instrument.
- [`sendMIDIEvent(_:data1:)`](avaudiounitmidiinstrument/sendmidievent(__data1_)~b537c8.md) — Sends a MIDI event which contains one data byte to the instrument.
- [`sendMIDIEvent(_:data1:data2:)`](avaudiounitmidiinstrument/sendmidievent(__data1_data2_)~a7367c.md) — Sends a MIDI event which contains two data bytes to the instrument.
- [`sendMIDISysExEvent(_:)`](avaudiounitmidiinstrument/sendmidisysexevent(__)~b7ed51.md) — Sends a MIDI System Exclusive event to the instrument.
- [`sendPitchBend(_:onChannel:)`](avaudiounitmidiinstrument/sendpitchbend(__onchannel_)~188d5a.md) — Sends a MIDI Pitch Bend event to the instrument.
- [`sendPressure(_:onChannel:)`](avaudiounitmidiinstrument/sendpressure(__onchannel_)~77e4d7.md) — Sends a MIDI channel pressure event to the instrument.
- [`sendPressure(forKey:withValue:onChannel:)`](avaudiounitmidiinstrument/sendpressure(forkey_withvalue_onchannel_)~2a1518.md) — Sends a MIDI Polyphonic key pressure event to the instrument.
- [`sendProgramChange(_:onChannel:)`](avaudiounitmidiinstrument/sendprogramchange(__onchannel_)~079d4c.md) — Sends MIDI Program Change and Bank Select events to the instrument.
- [`sendProgramChange(_:bankMSB:bankLSB:onChannel:)`](avaudiounitmidiinstrument/sendprogramchange(__bankmsb_banklsb_onchannel_)~ee331c.md) — Sends MIDI Program Change and Bank Select events to the instrument.
- [`send(_:)`](avaudiounitmidiinstrument/send(__)~7c4fd8.md) — Sends a MIDI event list to the instrument.

### Starting and stopping play

- [`startNote(_:withVelocity:onChannel:)`](avaudiounitmidiinstrument/startnote(__withvelocity_onchannel_)~ab5402.md) — Sends a MIDI Note On event to the instrument.
- [`stopNote(_:onChannel:)`](avaudiounitmidiinstrument/stopnote(__onchannel_)~eafeae.md) — Sends a MIDI Note Off event to the instrument.

## Relationships

### Inherits From

- [`AVAudioUnit`](avaudiounit.md) — A subclass of the audio node class that, processes audio either in real time or nonreal time, depending on the type of the audio unit.

### Inherited By

- [`AVAudioUnitSampler`](avaudiounitsampler.md) — An object that you configure with one or more instrument samples, based on Apple’s Sampler audio unit.

### Conforms To

- [`AVAudio3DMixing`](avaudio3dmixing.md) — A collection of properties that define 3D mixing properties.
- [`AVAudioMixing`](avaudiomixing.md) — A collection of properties that are applicable to the input bus of a mixer node.
- [`AVAudioStereoMixing`](avaudiostereomixing.md) — A protocol that defines stereo mixing properties a mixer uses.
- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
