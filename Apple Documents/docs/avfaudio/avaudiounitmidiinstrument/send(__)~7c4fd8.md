---
title: "send(_:)"
path: /documentation/avfaudio/avaudiounitmidiinstrument/send(_:)
url: https://developer.apple.com/documentation/avfaudio/avaudiounitmidiinstrument/send(_:)
kind: method
module: AVFAudio
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+"
---

# send(_:)

*Instance Method*

Sends a MIDI event list to the instrument.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+

```swift
func send(_ eventList: UnsafePointer<MIDIEventList>)
```

## Parameters

- `eventList`: The MIDI event list.

## See Also

### Sending MIDI events

- [`sendController(_:withValue:onChannel:)`](sendcontroller(__withvalue_onchannel_)~0fdf2d.md) — Sends a MIDI controller event to the instrument.
- [`sendMIDIEvent(_:data1:)`](sendmidievent(__data1_)~b537c8.md) — Sends a MIDI event which contains one data byte to the instrument.
- [`sendMIDIEvent(_:data1:data2:)`](sendmidievent(__data1_data2_)~a7367c.md) — Sends a MIDI event which contains two data bytes to the instrument.
- [`sendMIDISysExEvent(_:)`](sendmidisysexevent(__)~b7ed51.md) — Sends a MIDI System Exclusive event to the instrument.
- [`sendPitchBend(_:onChannel:)`](sendpitchbend(__onchannel_)~188d5a.md) — Sends a MIDI Pitch Bend event to the instrument.
- [`sendPressure(_:onChannel:)`](sendpressure(__onchannel_)~77e4d7.md) — Sends a MIDI channel pressure event to the instrument.
- [`sendPressure(forKey:withValue:onChannel:)`](sendpressure(forkey_withvalue_onchannel_)~2a1518.md) — Sends a MIDI Polyphonic key pressure event to the instrument.
- [`sendProgramChange(_:onChannel:)`](sendprogramchange(__onchannel_)~079d4c.md) — Sends MIDI Program Change and Bank Select events to the instrument.
- [`sendProgramChange(_:bankMSB:bankLSB:onChannel:)`](sendprogramchange(__bankmsb_banklsb_onchannel_)~ee331c.md) — Sends MIDI Program Change and Bank Select events to the instrument.
