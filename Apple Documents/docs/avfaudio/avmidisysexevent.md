---
title: "AVMIDISysexEvent"
path: /documentation/avfaudio/avmidisysexevent
url: https://developer.apple.com/documentation/avfaudio/avmidisysexevent
kind: class
module: AVFAudio
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+"
---

# AVMIDISysexEvent

*Class*

An object that represents a MIDI system exclusive message.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+

```swift
class AVMIDISysexEvent
```

## Overview

You can’t modify the size and contents of this event once you create it.

## Topics

### Creating a system exclusive event

- [`init(data:)`](avmidisysexevent/init(data_)~bd64cf.md) — Creates a system event with the data you specify.

### Getting the event size

- [`sizeInBytes`](avmidisysexevent/sizeinbytes.md) — The size of the data that this event contains.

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
- [`AVMIDIMetaEvent`](avmidimetaevent.md) — An object that represents MIDI meta event messages.
