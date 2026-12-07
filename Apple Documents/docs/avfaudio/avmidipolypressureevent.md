---
title: "AVMIDIPolyPressureEvent"
path: /documentation/avfaudio/avmidipolypressureevent
url: https://developer.apple.com/documentation/avfaudio/avmidipolypressureevent
kind: class
module: AVFAudio
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+"
---

# AVMIDIPolyPressureEvent

*Class*

An object that represents a MIDI poly or key pressure event.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+

```swift
class AVMIDIPolyPressureEvent
```

## Topics

### Creating a poly pressure event

- [`init(channel:key:pressure:)`](avmidipolypressureevent/init(channel_key_pressure_)~37bd23.md) — Creates an event with a channel, MIDI key number, and a key pressure value.

### Configuring a poly pressure event

- [`key`](avmidipolypressureevent/key.md) — The MIDI key number.
- [`pressure`](avmidipolypressureevent/pressure.md) — The poly pressure value for the requested key.

## Relationships

### Inherits From

- [`AVMIDIChannelEvent`](avmidichannelevent.md) — A base class for all MIDI messages that operate on a single MIDI channel.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Handling MIDI channel events

- [`AVMIDIChannelEvent`](avmidichannelevent.md) — A base class for all MIDI messages that operate on a single MIDI channel.
- [`AVMIDIChannelPressureEvent`](avmidichannelpressureevent.md) — An object that represents a MIDI channel pressure message.
- [`AVMIDIProgramChangeEvent`](avmidiprogramchangeevent.md) — An object that represents a MIDI program or patch change message.
- [`AVMIDIPitchBendEvent`](avmidipitchbendevent.md) — An object that represents a MIDI pitch bend message.
- [`AVMIDIControlChangeEvent`](avmidicontrolchangeevent.md) — An object that represents a MIDI control change message.
