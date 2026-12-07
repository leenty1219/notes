---
title: "sendPitchBend(_:onChannel:)"
path: /documentation/avfaudio/avaudiounitmidiinstrument/sendpitchbend(_:onchannel:)
url: https://developer.apple.com/documentation/avfaudio/avaudiounitmidiinstrument/sendpitchbend(_:onchannel:)
kind: method
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+"
---

# sendPitchBend(_:onChannel:)

*Instance Method*

Sends a MIDI Pitch Bend event to the instrument.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+

```swift
func sendPitchBend(_ pitchbend: UInt16, onChannel channel: UInt8)
```

## Parameters

- `pitchbend`: Value of the pitchbend. The valid range of values is `0` to `16383`.
- `channel`: The channel number to send the event to. The valid range of values is `0` to `15`.

## Discussion

If this method isn’t invoked, then the system uses the default pitch bend value of `8192` (no pitch).

## See Also

### Sending MIDI events

- [`sendController(_:withValue:onChannel:)`](sendcontroller(__withvalue_onchannel_)~0fdf2d.md) — Sends a MIDI controller event to the instrument.
- [`sendMIDIEvent(_:data1:)`](sendmidievent(__data1_)~b537c8.md) — Sends a MIDI event which contains one data byte to the instrument.
- [`sendMIDIEvent(_:data1:data2:)`](sendmidievent(__data1_data2_)~a7367c.md) — Sends a MIDI event which contains two data bytes to the instrument.
- [`sendMIDISysExEvent(_:)`](sendmidisysexevent(__)~b7ed51.md) — Sends a MIDI System Exclusive event to the instrument.
- [`sendPressure(_:onChannel:)`](sendpressure(__onchannel_)~77e4d7.md) — Sends a MIDI channel pressure event to the instrument.
- [`sendPressure(forKey:withValue:onChannel:)`](sendpressure(forkey_withvalue_onchannel_)~2a1518.md) — Sends a MIDI Polyphonic key pressure event to the instrument.
- [`sendProgramChange(_:onChannel:)`](sendprogramchange(__onchannel_)~079d4c.md) — Sends MIDI Program Change and Bank Select events to the instrument.
- [`sendProgramChange(_:bankMSB:bankLSB:onChannel:)`](sendprogramchange(__bankmsb_banklsb_onchannel_)~ee331c.md) — Sends MIDI Program Change and Bank Select events to the instrument.
- [`send(_:)`](send(__)~7c4fd8.md) — Sends a MIDI event list to the instrument.
