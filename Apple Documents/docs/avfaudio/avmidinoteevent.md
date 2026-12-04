---
title: "AVMIDINoteEvent"
path: /documentation/avfaudio/avmidinoteevent
url: https://developer.apple.com/documentation/avfaudio/avmidinoteevent
kind: class
module: AVFAudio
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+"
---

# AVMIDINoteEvent

*Class*

An object that represents MIDI note on or off messages.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+

```swift
class AVMIDINoteEvent
```

## Topics

### Creating a MIDI note event

- [`init(channel:key:velocity:duration:)`](avmidinoteevent/init(channel_key_velocity_duration_)~f2f196.md) — Creates an event with a MIDI channel, key number, velocity, and duration.

### Configuring a MIDI note event

- [`channel`](avmidinoteevent/channel.md) — The MIDI channel.
- [`key`](avmidinoteevent/key.md) — The MIDI key number.
- [`velocity`](avmidinoteevent/velocity.md) — The MIDI velocity.
- [`duration`](avmidinoteevent/duration.md) — The duration for the note, in beats.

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

### Handling MIDI events

- [`AVMIDIMetaEvent`](avmidimetaevent.md) — An object that represents MIDI meta event messages.
- [`AVMIDISysexEvent`](avmidisysexevent.md) — An object that represents a MIDI system exclusive message.
