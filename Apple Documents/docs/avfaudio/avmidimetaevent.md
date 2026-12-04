---
title: "AVMIDIMetaEvent"
path: /documentation/avfaudio/avmidimetaevent
url: https://developer.apple.com/documentation/avfaudio/avmidimetaevent
kind: class
module: AVFAudio
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+"
---

# AVMIDIMetaEvent

*Class*

An object that represents MIDI meta event messages.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+

```swift
class AVMIDIMetaEvent
```

## Overview

You can’t modify the size and contents of this event once you create it. This doesn’t verify that the content matches the MIDI specification.

You can only add [`AVMIDIMetaEvent.EventType.tempo`](avmidimetaevent/eventtype/tempo.md), [`AVMIDIMetaEvent.EventType.smpteOffset`](avmidimetaevent/eventtype/smpteoffset.md), or [`AVMIDIMetaEvent.EventType.timeSignature`](avmidimetaevent/eventtype/timesignature.md) to a sequence’s tempo track.

## Topics

### Creating a meta event

- [`init(type:data:)`](avmidimetaevent/init(type_data_)~4b5757.md) — Creates an event with a MIDI meta event type and data.

### Getting the meta event type

- [`type`](avmidimetaevent/type.md) — The type of meta event.
- [`AVMIDIMetaEvent.EventType`](avmidimetaevent/eventtype.md) — Constants that represent the types of meta events.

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

- [`AVMIDINoteEvent`](avmidinoteevent.md) — An object that represents MIDI note on or off messages.
- [`AVMIDISysexEvent`](avmidisysexevent.md) — An object that represents a MIDI system exclusive message.
