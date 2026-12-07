---
title: "AVMIDIControlChangeEvent"
path: /documentation/avfaudio/avmidicontrolchangeevent
url: https://developer.apple.com/documentation/avfaudio/avmidicontrolchangeevent
kind: class
module: AVFAudio
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+"
---

# AVMIDIControlChangeEvent

*Class*

An object that represents a MIDI control change message.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+

```swift
class AVMIDIControlChangeEvent
```

## Topics

### Creating a control change event

- [`init(channel:messageType:value:)`](avmidicontrolchangeevent/init(channel_messagetype_value_)~fba433.md) — Creates an event with a channel, control change type, and a value.

### Inspecting a control change event

- [`value`](avmidicontrolchangeevent/value.md) — The value of the control change event.
- [`messageType`](avmidicontrolchangeevent/messagetype-swift.property.md) — The type of control change message.
- [`AVMIDIControlChangeEvent.MessageType`](avmidicontrolchangeevent/messagetype-swift.enum.md) — Constants that represents control change event types.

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
- [`AVMIDIPolyPressureEvent`](avmidipolypressureevent.md) — An object that represents a MIDI poly or key pressure event.
- [`AVMIDIPitchBendEvent`](avmidipitchbendevent.md) — An object that represents a MIDI pitch bend message.
