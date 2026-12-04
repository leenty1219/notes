---
title: "sendPressure(forKey:withValue:onChannel:)"
path: /documentation/avfaudio/avaudiounitmidiinstrument/sendpressure(forkey:withvalue:onchannel:)
url: https://developer.apple.com/documentation/avfaudio/avaudiounitmidiinstrument/sendpressure(forkey:withvalue:onchannel:)
kind: method
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+"
---

# sendPressure(forKey:withValue:onChannel:)

*Instance Method*

Sends a MIDI Polyphonic key pressure event to the instrument.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+

```swift
func sendPressure(forKey key: UInt8, withValue value: UInt8, onChannel channel: UInt8)
```

## Parameters

- `key`: The key (note) number to which the pressure event applies. The valid range is `0` to `127`.
- `value`: The value of the pressure. The valid range is `0` to `127`.
- `channel`: The channel number to send the event to. The valid range is `0` to `15`.

## See Also

### Sending MIDI events

- [`sendController(_:withValue:onChannel:)`](sendcontroller(__withvalue_onchannel_)~0fdf2d.md) — Sends a MIDI controller event to the instrument.
- [`sendMIDIEvent(_:data1:)`](sendmidievent(__data1_)~b537c8.md) — Sends a MIDI event which contains one data byte to the instrument.
- [`sendMIDIEvent(_:data1:data2:)`](sendmidievent(__data1_data2_)~a7367c.md) — Sends a MIDI event which contains two data bytes to the instrument.
- [`sendMIDISysExEvent(_:)`](sendmidisysexevent(__)~b7ed51.md) — Sends a MIDI System Exclusive event to the instrument.
- [`sendPitchBend(_:onChannel:)`](sendpitchbend(__onchannel_)~188d5a.md) — Sends a MIDI Pitch Bend event to the instrument.
- [`sendPressure(_:onChannel:)`](sendpressure(__onchannel_)~77e4d7.md) — Sends a MIDI channel pressure event to the instrument.
- [`sendProgramChange(_:onChannel:)`](sendprogramchange(__onchannel_)~079d4c.md) — Sends MIDI Program Change and Bank Select events to the instrument.
- [`sendProgramChange(_:bankMSB:bankLSB:onChannel:)`](sendprogramchange(__bankmsb_banklsb_onchannel_)~ee331c.md) — Sends MIDI Program Change and Bank Select events to the instrument.
- [`send(_:)`](send(__)~7c4fd8.md) — Sends a MIDI event list to the instrument.
