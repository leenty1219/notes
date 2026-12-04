---
title: "AVMusicEvent"
path: /documentation/avfaudio/avmusicevent
url: https://developer.apple.com/documentation/avfaudio/avmusicevent
kind: class
module: AVFAudio
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+"
---

# AVMusicEvent

*Class*

A base class for the events you associate with a music track.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+

```swift
class AVMusicEvent
```

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Inherited By

- [`AVAUPresetEvent`](avaupresetevent.md) — An object that represents a preset load and change on the music track’s destination audio unit.
- [`AVExtendedNoteOnEvent`](avextendednoteonevent.md) — An object that represents a custom extension of a MIDI note on event.
- [`AVExtendedTempoEvent`](avextendedtempoevent.md) — An object that represents a tempo change to a specific beats-per-minute value.
- [`AVMIDIChannelEvent`](avmidichannelevent.md) — A base class for all MIDI messages that operate on a single MIDI channel.
- [`AVMIDIMetaEvent`](avmidimetaevent.md) — An object that represents MIDI meta event messages.
- [`AVMIDINoteEvent`](avmidinoteevent.md) — An object that represents MIDI note on or off messages.
- [`AVMIDISysexEvent`](avmidisysexevent.md) — An object that represents a MIDI system exclusive message.
- [`AVMusicUserEvent`](avmusicuserevent.md) — An object that represents a custom user message.
- [`AVParameterEvent`](avparameterevent.md) — An object that represents a parameter event on a music track’s destination.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Handling music events

- [`AVMusicUserEvent`](avmusicuserevent.md) — An object that represents a custom user message.
- [`AVParameterEvent`](avparameterevent.md) — An object that represents a parameter event on a music track’s destination.
- [`AVAUPresetEvent`](avaupresetevent.md) — An object that represents a preset load and change on the music track’s destination audio unit.
- [`AVExtendedTempoEvent`](avextendedtempoevent.md) — An object that represents a tempo change to a specific beats-per-minute value.
- [`AVExtendedNoteOnEvent`](avextendednoteonevent.md) — An object that represents a custom extension of a MIDI note on event.
