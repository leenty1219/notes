---
title: "AVMIDIChannelEvent"
path: /documentation/avfaudio/avmidichannelevent
url: https://developer.apple.com/documentation/avfaudio/avmidichannelevent
kind: class
module: AVFAudio
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+"
---

# AVMIDIChannelEvent

*Class*

A base class for all MIDI messages that operate on a single MIDI channel.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+

```swift
class AVMIDIChannelEvent
```

## Topics

### Configuring a channel event

- [`channel`](avmidichannelevent/channel.md) — The MIDI channel.

## Relationships

### Inherits From

- [`AVMusicEvent`](avmusicevent.md) — A base class for the events you associate with a music track.

### Inherited By

- [`AVMIDIChannelPressureEvent`](avmidichannelpressureevent.md) — An object that represents a MIDI channel pressure message.
- [`AVMIDIControlChangeEvent`](avmidicontrolchangeevent.md) — An object that represents a MIDI control change message.
- [`AVMIDIPitchBendEvent`](avmidipitchbendevent.md) — An object that represents a MIDI pitch bend message.
- [`AVMIDIPolyPressureEvent`](avmidipolypressureevent.md) — An object that represents a MIDI poly or key pressure event.
- [`AVMIDIProgramChangeEvent`](avmidiprogramchangeevent.md) — An object that represents a MIDI program or patch change message.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Handling MIDI channel events

- [`AVMIDIChannelPressureEvent`](avmidichannelpressureevent.md) — An object that represents a MIDI channel pressure message.
- [`AVMIDIProgramChangeEvent`](avmidiprogramchangeevent.md) — An object that represents a MIDI program or patch change message.
- [`AVMIDIPolyPressureEvent`](avmidipolypressureevent.md) — An object that represents a MIDI poly or key pressure event.
- [`AVMIDIPitchBendEvent`](avmidipitchbendevent.md) — An object that represents a MIDI pitch bend message.
- [`AVMIDIControlChangeEvent`](avmidicontrolchangeevent.md) — An object that represents a MIDI control change message.
